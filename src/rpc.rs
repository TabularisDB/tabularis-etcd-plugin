use crate::{
    error::{CANCELLED, RpcError},
    handlers::{self, Queries},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
    time::Duration,
};
use tokio::{
    io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader},
    sync::oneshot,
    task::JoinSet,
};

const MAX_LINE: usize = 128 * 1024;
const MAX_IN_FLIGHT: usize = 16;

pub fn handle_line(line: &str) -> Option<Value> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("cannot start RPC runtime");
    let result = runtime.block_on(handle_line_async(line));
    runtime.shutdown_background();
    result
}

fn parse(line: &[u8]) -> Result<Option<Value>, Value> {
    if line.len() > MAX_LINE {
        return Err(RpcError(-32600, "Request too large").response(&Value::Null));
    }
    if line.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    let req: Value = serde_json::from_slice(line)
        .map_err(|_| RpcError(-32700, "Parse error").response(&Value::Null))?;
    if req["jsonrpc"] != "2.0"
        || !req["method"].is_string()
        || !matches!(req["id"], Value::Number(_) | Value::String(_) | Value::Null)
    {
        return Err(RpcError(-32600, "Invalid Request").response(&Value::Null));
    }
    Ok(Some(req))
}

async fn reply(queries: &Queries, req: &Value) -> Value {
    let id = &req["id"];
    match handlers::dispatch(queries, req["method"].as_str().unwrap(), &req["params"]).await {
        Ok(result) => {
            let mut response = json!({"jsonrpc":"2.0", "id":id});
            response["result"] = result;
            response
        }
        Err(err) => err.response(id),
    }
}

pub async fn handle_line_async(line: &str) -> Option<Value> {
    static QUERIES: LazyLock<Queries> = LazyLock::new(Queries::default);
    match parse(line.as_bytes()) {
        Ok(Some(req)) if req.get("id").is_some() => Some(reply(&QUERIES, &req).await),
        Err(err) => Some(err),
        _ => None,
    }
}

// Preserve partial input across select! iterations, discarding oversized frames
// through the next newline without allocating for their remaining bytes.
async fn next_line(reader: &mut BufReader<io::Stdin>, buf: &mut Vec<u8>) -> io::Result<bool> {
    loop {
        let bytes = reader.fill_buf().await?;
        if bytes.is_empty() {
            return Ok(!buf.is_empty());
        }
        let end = bytes.iter().position(|b| *b == b'\n');
        let n = end.unwrap_or(bytes.len());
        buf.extend_from_slice(&bytes[..n.min(MAX_LINE + 1 - buf.len())]);
        reader.consume(n + usize::from(end.is_some()));
        if end.is_some() {
            return Ok(true);
        }
    }
}

async fn send(stdout: &mut io::Stdout, response: Value) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(&response)?;
    bytes.push(b'\n');
    stdout.write_all(&bytes).await?;
    stdout.flush().await
}

async fn run_request(
    queries: Arc<Queries>,
    req: Value,
    cancel: oneshot::Receiver<()>,
    mut closing: tokio::sync::watch::Receiver<bool>,
) -> Value {
    // A short grace period lets a piped single-shot read complete after EOF.
    let shutdown = async {
        let _ = closing.changed().await;
        tokio::time::sleep(Duration::from_secs(1)).await;
    };
    let read = matches!(
        req["method"].as_str(),
        Some("execute_query" | "execute_read_only_query")
    );
    tokio::select! {
        biased;
        result = reply(&queries, &req) => result,
        _ = cancel => CANCELLED.response(&req["id"]),
        _ = shutdown, if read => CANCELLED.response(&req["id"]),
    }
}

pub async fn serve() -> io::Result<()> {
    let queries = Arc::new(Queries::default());
    let mut reader = BufReader::new(io::stdin());
    let mut line = Vec::new();
    let mut stdout = io::stdout();
    let mut tasks = JoinSet::<Value>::new();
    let mut active = HashMap::<Value, Option<oneshot::Sender<()>>>::new();
    let mut eof = false;
    let (closed, _) = tokio::sync::watch::channel(false);
    while !eof || !tasks.is_empty() {
        tokio::select! {
            biased;
            Some(done) = tasks.join_next(), if !tasks.is_empty() => {
                let result = done.map_err(io::Error::other)?;
                active.remove(&result["id"]);
                send(&mut stdout, result).await?;
                continue;
            }
            input = next_line(&mut reader, &mut line), if !eof => {
                if !input? {
                    eof = true;
                    closed.send_replace(true);
                    continue;
                }
            }
        }
        let parsed = parse(&line);
        line.clear();
        let req = match parsed {
            Err(err) => {
                send(&mut stdout, err).await?;
                continue;
            }
            Ok(None) => continue,
            Ok(Some(req)) => req,
        };
        let method = req["method"].as_str().unwrap();
        let Some(id) = req.get("id") else {
            if method == "cancel"
                && let Some(target) = req["params"].get("id")
                && let Some(tx) = active.get_mut(target).and_then(Option::take)
            {
                let _ = tx.send(());
            }
            continue;
        };
        if !matches!(
            method,
            "execute_query" | "execute_read_only_query" | "test_connection" | "ping"
        ) {
            send(&mut stdout, reply(&queries, &req).await).await?;
        } else if tasks.len() >= MAX_IN_FLIGHT || active.contains_key(id) {
            let err = RpcError(-32000, "Too many active requests or duplicate id");
            send(&mut stdout, err.response(id)).await?;
        } else {
            let (tx, cancel) = oneshot::channel();
            active.insert(id.clone(), Some(tx));
            tasks.spawn(run_request(
                queries.clone(),
                req,
                cancel,
                closed.subscribe(),
            ));
        }
    }
    Ok(())
}
