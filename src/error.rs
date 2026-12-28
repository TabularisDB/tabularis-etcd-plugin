use serde_json::{Value, json};

pub struct RpcError(pub i32, pub &'static str);

impl RpcError {
    pub fn response(self, id: &Value) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "error": {"code": self.0, "message": self.1}})
    }
}

pub const INVALID_PARAMS: RpcError = RpcError(
    -32602,
    "Expected params.params with a hostname or IP address and an optional port from 1 to 65535",
);
pub const TOO_LARGE: RpcError = RpcError(
    -32000,
    "Result too large; reduce the page size or narrow the prefix",
);
pub const CANCELLED: RpcError = RpcError(-32800, "Request cancelled");
