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

#[tokio::test]
async fn rejects_unimplemented_reads() {
    for method in [
        "get_databases",
        "get_tables",
        "get_columns",
        "execute_query",
        "count_query",
    ] {
        let reply = call(method, json!({"host":"localhost", "password":"secret"})).await;
        assert_eq!(reply["error"]["code"], -32000);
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
