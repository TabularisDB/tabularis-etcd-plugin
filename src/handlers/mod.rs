mod metadata;
mod query;

use crate::{client, error::RpcError};
use serde_json::Value;

pub use query::Queries;

pub async fn dispatch(queries: &Queries, method: &str, params: &Value) -> Result<Value, RpcError> {
    match method {
        "initialize" => queries.initialize(params),
        "classify_query" => Ok(queries.classify(params)),
        "test_connection" => {
            client::check_connection(params).await?;
            Ok(serde_json::json!({"success": true}))
        }
        "ping" => client::check_connection(params).await.map(|()| Value::Null),
        "get_schemas" | "get_views" | "get_routines" | "get_triggers" | "get_foreign_keys"
        | "get_indexes" => Ok(Value::Array(Vec::new())),
        "get_databases"
        | "get_tables"
        | "get_columns"
        | "get_schema_snapshot"
        | "get_all_columns_batch" => metadata::discover(method, params),
        "get_all_foreign_keys_batch" => Ok(serde_json::json!({})),
        "execute_query" | "execute_read_only_query" => queries.execute(params).await,
        "insert_record" | "update_record" | "delete_record" => {
            Err(RpcError(-32001, "The etcd driver is read-only"))
        }
        _ => Err(RpcError(-32601, "Method not found")),
    }
}
