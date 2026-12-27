use etcd_plugin::handle_line_async;
use serde_json::{Value, json};

pub async fn call(method: &str, connection: Value) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": "test", "method": method,
        "params": {"params": connection}
    });
    let reply = handle_line_async(&request.to_string()).await.unwrap();
    assert_eq!(reply["jsonrpc"], "2.0");
    assert_eq!(reply["id"], "test");
    assert_ne!(reply.get("result").is_some(), reply.get("error").is_some());
    reply
}
