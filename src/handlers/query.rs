use crate::error::{RpcError, UNAVAILABLE};
use serde_json::Value;

/// Future entry point for exact-key and bounded prefix reads.
pub fn execute(_params: &Value) -> Result<Value, RpcError> {
    Err(UNAVAILABLE)
}
