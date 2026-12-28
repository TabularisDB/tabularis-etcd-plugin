use crate::error::RpcError;
use serde_json::{Value, json};

pub const COLUMNS: [&str; 6] = [
    "key",
    "value",
    "create_revision",
    "mod_revision",
    "version",
    "lease",
];

fn columns() -> Value {
    Value::Array(COLUMNS.iter().map(|name| json!({
        "name": name, "data_type": if matches!(*name, "key" | "value") { "TEXT" } else { "BIGINT" },
        "is_nullable": false, "default_value": null, "is_pk": *name == "key",
        "is_auto_increment": false, "character_maximum_length": null,
        "numeric_precision": null, "numeric_scale": null
    })).collect())
}

pub fn discover(method: &str, params: &Value) -> Result<Value, RpcError> {
    Ok(match method {
        "get_databases" => json!(["etcd"]),
        "get_tables" => json!([{"name":"keys", "schema":null}]),
        "get_columns" if params["table"] == "keys" => columns(),
        "get_schema_snapshot" => json!([{"name":"keys", "columns":columns(), "foreign_keys":[]}]),
        "get_all_columns_batch" => {
            let tables = params["tables"]
                .as_array()
                .ok_or(RpcError(-32602, "Expected a tables array"))?;
            if tables.iter().any(|t| t == "keys") {
                json!({"keys":columns()})
            } else {
                json!({})
            }
        }
        _ => return Err(RpcError(-32602, "Expected table keys")),
    })
}
