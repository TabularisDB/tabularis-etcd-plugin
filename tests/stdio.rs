use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn run_plugin(input: &str) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_etcd-plugin"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn stalled_server_does_not_block_other_replies_and_times_out() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let ping = json!({"jsonrpc":"2.0", "method":"ping", "id":1, "params":{"params":{
        "host":"127.0.0.1", "port":port, "ssl_mode":"disable"
    }}});
    let quick = json!({"jsonrpc":"2.0", "method":"test_connection", "id":"fast",
        "params":{"params":{"host":"127.0.0.1", "ssl_mode":"disabled", "username":"user"}}});
    let start = std::time::Instant::now();
    let replies = run_plugin(&format!("{ping}\n{quick}\n"));
    assert!(start.elapsed() < std::time::Duration::from_secs(8));
    listener.set_nonblocking(true).unwrap();
    assert!(listener.accept().is_ok());
    assert_eq!(replies.len(), 2);
    assert_eq!(replies[0]["id"], "fast");
    assert_eq!(replies[0]["error"]["code"], -32000);
    assert_eq!(replies[1]["id"], 1);
    assert_eq!(
        replies[1]["error"]["message"],
        "etcd connection check timed out"
    );
}

#[test]
fn burst_over_concurrency_limit_drains_once_per_id_on_eof() {
    let input: String = (0..40)
        .map(|id| {
            let req = json!({"jsonrpc":"2.0","id":id,"method":"initialize"});
            format!("{req}\n")
        })
        .collect();
    let mut replies = run_plugin(&input);
    replies.sort_by_key(|reply| reply["id"].as_u64());
    assert_eq!(replies.len(), 40);
    for (id, reply) in replies.into_iter().enumerate() {
        assert_eq!(reply, json!({"jsonrpc":"2.0","id":id,"result":null}));
    }
}

#[test]
fn cancellation_remains_available_at_capacity() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut input = String::new();
    for id in 0..17 {
        let req = json!({"jsonrpc":"2.0","id":id,"method":"execute_query","params":{
            "params":{"host":"127.0.0.1","port":listener.local_addr().unwrap().port(),"ssl_mode":"disable"},
            "query":"GET \"/demo/test\""}});
        input.push_str(&format!("{req}\n"));
    }
    for id in (0..16).chain([0, 99]) {
        let cancel = json!({"jsonrpc":"2.0","method":"cancel","params":{"id":id}});
        input.push_str(&format!("{cancel}\n"));
    }
    let start = std::time::Instant::now();
    let mut replies = run_plugin(&input);
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    replies.sort_by_key(|r| r["id"].as_u64());
    assert_eq!(replies.len(), 17);
    for (id, reply) in replies.iter().enumerate() {
        assert_eq!(reply["id"], id);
        assert_eq!(
            reply["error"]["code"],
            if id == 16 { -32000 } else { -32800 }
        );
    }
}

#[test]
fn oversized_input_is_discarded_and_browse_scope_is_enforced() {
    let mut input = "x".repeat(140_000);
    input.push_str(r#"
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"settings":{"prefix":"/demo/"}}}
{"jsonrpc":"2.0","id":2,"method":"classify_query","params":{"query":"SELECT * FROM \"keys\" LIMIT 20"}}
{"jsonrpc":"2.0","id":3,"method":"execute_query","params":{"query":"GET \"/demo-other/outside\""}}
"#);
    let replies = run_plugin(&input);
    assert_eq!(replies.len(), 4);
    assert_eq!(replies[0]["error"]["code"], -32600);
    assert_eq!(replies[2]["result"]["kind"], "select");
    assert_eq!(
        replies[3]["error"]["message"],
        "Key outside configured prefix"
    );
}

#[test]
fn process_recovers_after_parse_error_and_exits_on_eof() {
    let mut replies = run_plugin(
        r#"bad JSON
{"jsonrpc":"2.0","method":"cancel","params":{"id":9}}
{"jsonrpc":"2.0","method":"initialize","params":{"settings":{}},"id":1}
{"jsonrpc":"2.0","method":"ping","params":{"params":{"host":"localhost","port":2379,"ssl_mode":"preferred"}},"id":2}
"#,
    );
    replies.sort_by_key(|reply| reply["id"].as_u64());
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["error"]["code"], -32700);
    assert!(replies[0]["id"].is_null());
    assert_eq!(replies[1], json!({"jsonrpc":"2.0","id":1,"result":null}));
    assert_eq!(replies[2]["id"], 2);
    assert_eq!(replies[2]["error"]["code"], -32000);
}
