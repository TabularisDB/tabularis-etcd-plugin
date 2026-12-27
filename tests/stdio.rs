use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn process_recovers_after_parse_error_and_exits_on_eof() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_etcd-plugin"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let input = r#"bad JSON
{"jsonrpc":"2.0","method":"cancel","params":{"id":9}}
{"jsonrpc":"2.0","method":"initialize","params":{"settings":{}},"id":1}
{"jsonrpc":"2.0","method":"ping","params":{"params":{"host":"localhost","port":2379}},"id":2}
"#;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let replies: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["error"]["code"], -32700);
    assert!(replies[0]["id"].is_null());
    assert_eq!(replies[1], json!({"jsonrpc":"2.0","id":1,"result":null}));
    assert_eq!(replies[2]["id"], 2);
    assert_eq!(replies[2]["error"]["code"], -32000);
}
