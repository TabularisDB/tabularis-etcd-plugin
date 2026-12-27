use crate::error::{INVALID_PARAMS, RpcError, UNAVAILABLE};
use crate::models::ConnectionParams;
use serde::Deserialize;
use serde_json::Value;

pub fn check_connection(params: &Value) -> Result<Value, RpcError> {
    let connection =
        ConnectionParams::deserialize(&params["params"]).map_err(|_| INVALID_PARAMS)?;
    if connection.host.trim().is_empty() || connection.port == Some(0) {
        return Err(INVALID_PARAMS);
    }
    // Replace this error only after a real etcd round trip succeeds.
    Err(UNAVAILABLE)
}
