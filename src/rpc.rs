use crate::{error::RpcError, handlers};
use serde_json::{Value, json};

/// Blocking entry point for the interactive harness and synchronous callers.
pub fn handle_line(line: &str) -> Option<Value> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("cannot start RPC runtime");
    let result = runtime.block_on(handle_line_async(line));
    runtime.shutdown_background();
    result
}

/// Tabularis sends one JSON-RPC object per line. Notifications have no id.
pub async fn handle_line_async(line: &str) -> Option<Value> {
    if line.trim().is_empty() {
        return None;
    }
    let Ok(request) = serde_json::from_str::<Value>(line) else {
        return Some(RpcError(-32700, "Parse error").response(&Value::Null));
    };
    let invalid = || Some(RpcError(-32600, "Invalid Request").response(&Value::Null));
    let Some(method) = request["method"].as_str() else {
        return invalid();
    };
    if request["jsonrpc"] != "2.0" {
        return invalid();
    }
    let id = request.get("id")?;
    if !matches!(id, Value::Number(_) | Value::String(_) | Value::Null) {
        return invalid();
    }

    Some(match handlers::dispatch(method, &request["params"]).await {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(error) => error.response(id),
    })
}
