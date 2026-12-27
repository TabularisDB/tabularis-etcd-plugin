use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::task::JoinSet;

// Apply backpressure rather than spawning an unbounded number of gRPC clients.
const MAX_IN_FLIGHT: usize = 16;

async fn serve() -> io::Result<()> {
    let mut lines = BufReader::new(io::stdin()).lines();
    let mut stdout = io::stdout();
    let mut requests = JoinSet::new();
    let mut eof = false;
    while !eof || !requests.is_empty() {
        tokio::select! {
            line = lines.next_line(), if !eof && requests.len() < MAX_IN_FLIGHT => {
                match line? {
                    Some(line) => {
                        requests.spawn(async move { etcd_plugin::handle_line_async(&line).await });
                    }
                    None => eof = true,
                }
            }
            Some(reply) = requests.join_next(), if !requests.is_empty() => {
                // One writer, completion order. The host correlates replies by JSON-RPC id.
                if let Some(response) = reply.map_err(io::Error::other)? {
                    let mut bytes = serde_json::to_vec(&response)?;
                    bytes.push(b'\n');
                    stdout.write_all(&bytes).await?;
                    stdout.flush().await?;
                }
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(serve());
    // Do not wait indefinitely for abandoned DNS or filesystem workers on EOF.
    runtime.shutdown_background();
    result
}
