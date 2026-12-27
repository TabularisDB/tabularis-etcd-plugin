use crate::error::{RpcError, UNAVAILABLE};
use serde_json::Value;

/// Future entry point for the virtual keyspace and its columns.
pub fn discover(_params: &Value) -> Result<Value, RpcError> {
    Err(UNAVAILABLE)
}
