use etcd_plugin::handle_line;
use serde_json::{Value, json};

fn call(method: &str, connection: Value) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": "test", "method": method,
        "params": {"params": connection}
    });
    let reply = handle_line(&request.to_string()).unwrap();
    assert_eq!(reply["jsonrpc"], "2.0");
    assert_eq!(reply["id"], "test");
    assert_ne!(reply.get("result").is_some(), reply.get("error").is_some());
    reply
}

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
fn validates_nested_connection_fields_without_echoing_input() {
    for connection in [
        json!({}),
        json!({"host":" "}),
        json!({"host":"localhost","port":0}),
        json!({"host":"localhost","port":65536}),
        json!({"host":"localhost","port":"secret"}),
    ] {
        let reply = call("test_connection", connection);
        assert_eq!(reply["error"]["code"], -32602);
        assert!(!reply.to_string().contains("secret"));
    }
}

#[test]
fn never_claims_a_live_connection_or_read() {
    for method in [
        "test_connection",
        "ping",
        "get_databases",
        "get_tables",
        "get_columns",
        "execute_query",
        "count_query",
    ] {
        let reply = call(method, json!({"host":"localhost", "password":"secret"}));
        assert_eq!(reply["error"]["code"], -32000);
        assert!(!reply.to_string().contains("secret"));
    }
}

#[test]
fn distinguishes_empty_metadata_read_only_errors_and_optional_methods() {
    assert_eq!(call("get_schemas", json!({}))["result"], json!([]));
    for method in ["insert_record", "update_record", "delete_record"] {
        assert_eq!(call(method, json!({}))["error"]["code"], -32001);
    }
    let missing = call("get_create_table_sql", json!({}));
    assert_eq!(
        missing["error"],
        json!({"code":-32601,"message":"Method not found"})
    );
}

#[test]
fn manifest_matches_scaffold() {
    let manifest: Value = serde_json::from_str(include_str!("../.tabularium")).unwrap();
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["executable"], env!("CARGO_PKG_NAME"));
    assert_eq!(manifest["default_port"], 2379);
    assert_eq!(manifest["paradigms"], json!(["key-value"]));
    let capabilities = &manifest["capabilities"];
    assert_eq!(capabilities["single_database"], true);
    assert_eq!(capabilities["readonly"], true);
    for flag in [
        "schemas",
        "views",
        "routines",
        "manage_tables",
        "connection_string",
        "supports_ssl",
        "table_import",
        "table_export",
    ] {
        assert_eq!(capabilities[flag], false, "{flag}");
    }
}
