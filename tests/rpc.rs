mod common;

use common::call;
use etcd_plugin::handle_line;
use serde_json::json;

#[test]
fn rejects_bad_envelopes_and_ignores_notifications() {
    for line in [
        "null",
        "[]",
        "{}",
        r#"{"jsonrpc":"1.0","method":"ping","id":1}"#,
        r#"{"jsonrpc":"2.0","method":"ping","id":true}"#,
    ] {
        let reply = handle_line(line).unwrap();
        assert_eq!(reply["error"]["code"], -32600);
        assert!(reply["id"].is_null());
    }
    assert!(handle_line("  ").is_none());
    assert!(handle_line(r#"{"jsonrpc":"2.0","method":"cancel","params":{"id":1}}"#).is_none());
}

#[test]
fn explorer_has_one_consistent_static_table() {
    assert_eq!(rpc("get_databases", json!({}))["result"], json!(["etcd"]));
    assert_eq!(rpc("get_tables", json!({}))["result"][0]["name"], "keys");
    let snapshot = rpc("get_schema_snapshot", json!({}));
    let columns = &snapshot["result"][0]["columns"];
    assert_eq!(columns.as_array().unwrap().len(), 6);
    assert_eq!(columns[0]["is_pk"], true);
    let single = rpc("get_columns", json!({"table":"keys"}));
    assert_eq!(&single["result"], columns);
    assert_eq!(
        &rpc("get_all_columns_batch", json!({"tables":["keys"]}))["result"]["keys"],
        columns
    );
    assert!(
        rpc("get_columns", json!({"table":"other"}))
            .get("error")
            .is_some()
    );
}

fn rpc(method: &str, params: serde_json::Value) -> serde_json::Value {
    handle_line(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}).to_string())
        .unwrap()
}

#[test]
fn classification_and_execution_share_strict_parser() {
    for query in [r#"GET "a\"b""#, r#"PREFIX "/demo/""#] {
        assert_eq!(
            rpc("classify_query", json!({"query":query}))["result"]["kind"],
            "select"
        );
    }
    for query in [
        r#"GET """#,
        r#"PREFIX """#,
        "GET key",
        "DELETE secret",
        "PUT secret",
        r#"GET "x"; GET "y""#,
        r#"PREFIX "x" LIMIT 1"#,
        r#"SELECT * FROM "keys""#,
        r#"GET "bad\x00""#,
    ] {
        let params = json!({"query":query,"params":{"host":"localhost","ssl_mode":"disable","password":"secret"}});
        assert_eq!(
            rpc("classify_query", params.clone())["result"]["kind"],
            "unknown"
        );
        let reply = rpc("execute_query", params);
        assert_eq!(reply["error"]["code"], -32602);
        assert!(!reply.to_string().contains("secret"));
    }
}

#[tokio::test]
async fn distinguishes_empty_metadata_read_only_errors_and_optional_methods() {
    assert_eq!(call("get_schemas", json!({})).await["result"], json!([]));
    for method in ["insert_record", "update_record", "delete_record"] {
        assert_eq!(call(method, json!({})).await["error"]["code"], -32001);
    }
    let missing = call("get_create_table_sql", json!({})).await;
    assert_eq!(
        missing["error"],
        json!({"code":-32601,"message":"Method not found"})
    );
}
