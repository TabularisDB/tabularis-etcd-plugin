//! Interactive harness for the same dispatcher the host uses.
use serde_json::json;
use std::io::{self, BufRead};

fn main() -> io::Result<()> {
    eprintln!("Enter an RPC method (initialize, test_connection, get_tables) or exit.");
    for (index, line) in io::stdin().lock().lines().enumerate() {
        let line = line?;
        match line.trim() {
            "exit" | "quit" => break,
            "" => continue,
            method => {
                let request = json!({
                    "jsonrpc": "2.0", "id": index + 1, "method": method,
                    "params": {"params": {"host": "127.0.0.1", "port": 2379, "ssl_mode": "disable"}}
                });
                if let Some(response) = etcd_plugin::handle_line(&request.to_string()) {
                    println!("{response}");
                }
            }
        }
    }
    Ok(())
}
