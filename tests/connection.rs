//! P0 connection contract. No external server, certificates or fixed ports required.
mod common;

use common::call;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::{io::AsyncReadExt, net::TcpListener, time::timeout};

fn assert_error(reply: &Value, code: i32, message: &str) {
    assert!(
        !reply.to_string().contains("secret"),
        "sensitive input in RPC response"
    );
    assert_eq!(reply["error"]["code"], code);
    assert!(
        reply["error"]["message"]
            .as_str()
            .unwrap()
            .contains(message),
        "{reply}"
    );
}

#[test]
fn manifest_matches_connection_capabilities() {
    let manifest: Value = serde_json::from_str(include_str!("../.tabularium")).unwrap();
    assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(manifest["executable"], env!("CARGO_PKG_NAME"));
    assert_eq!(manifest["default_port"], 2379);
    assert_eq!(manifest["paradigms"], json!(["key-value"]));
    let capabilities = &manifest["capabilities"];
    assert_eq!(capabilities["single_database"], true);
    assert_eq!(capabilities["readonly"], true);
    assert_eq!(capabilities["supports_ssl"], true);
    for flag in [
        "schemas",
        "views",
        "routines",
        "manage_tables",
        "connection_string",
        "table_import",
        "table_export",
    ] {
        assert_eq!(capabilities[flag], false, "{flag}");
    }
}

#[tokio::test]
async fn rejects_invalid_hosts_and_ports_without_echoing_input() {
    for params in [
        json!({}),
        json!({"host":" "}),
        json!({"host":"secret@example.com"}),
        json!({"host":"https://secret"}),
        json!({"host":"localhost:2379"}),
        json!({"host":"[not-ipv6]"}),
        json!({"host":"localhost","port":0}),
        json!({"host":"localhost","port":-1}),
        json!({"host":"localhost","port":65536}),
        json!({"host":"localhost","port":"secret"}),
    ] {
        assert_error(
            &call("test_connection", params).await,
            -32602,
            "hostname or IP",
        );
    }
}

#[tokio::test]
async fn rejects_remote_plaintext_and_credentials_even_with_hidden_tls_paths() {
    for params in [
        json!({"host":"192.0.2.1", "ssl_mode":"disable"}),
        json!({"host":"2001:db8::1", "ssl_mode":"disabled"}),
        json!({"host":"localhost.example", "ssl_mode":"disable"}),
        json!({"host":"127.0.0.1", "ssl_mode":"disabled", "password":"secret"}),
        json!({"host":"::1", "ssl_mode":"disable", "ssl_ca":"secret", "username":"user"}),
        json!({"host":"192.0.2.1", "ssl_mode":"disabled", "ssl_key":"secret"}),
        json!({"host":"localhost", "ssl_mode":"disable", "username":"secret"}),
        json!({"host":"localhost", "ssl_mode":"disable", "password":"secret"}),
        json!({"host":"[::1]", "ssl_mode":"disabled", "username":"reader", "password":"secret"}),
    ] {
        assert_error(&call("ping", params).await, -32000, "anonymous loopback");
    }
}

#[tokio::test]
async fn rejects_opportunistic_and_unknown_tls_modes() {
    for mode in ["prefer", "preferred", "allow", "secret"] {
        let params = json!({"host":"localhost", "ssl_mode":mode});
        assert_error(&call("ping", params).await, -32000, "Select verified TLS");
    }
}

#[tokio::test]
async fn rejects_incomplete_login_and_client_identity_pairs() {
    for (params, message) in [
        (
            json!({"host":"localhost", "password":"secret"}),
            "username and password",
        ),
        (
            json!({"host":"localhost", "ssl_mode":"required", "username":"secret"}),
            "username and password",
        ),
        (
            json!({"host":"localhost", "ssl_mode":"verify-full", "password":"secret", "username":""}),
            "username and password",
        ),
        (
            json!({"host":"localhost", "ssl_mode":"verify_identity", "ssl_key":"secret"}),
            "certificate and key",
        ),
        (
            json!({"host":"localhost", "ssl_mode":"verify_ca", "ssl_cert":"secret"}),
            "certificate and key",
        ),
    ] {
        assert_error(&call("test_connection", params).await, -32602, message);
    }
}

#[tokio::test]
async fn tls_validates_ipv4_and_ipv6_before_loading_the_ca() {
    // A missing CA deterministically stops the probe before any DNS or network I/O.
    for host in ["127.0.0.1", "::1", "[::1]", "[2001:db8::1]", "etcd.example"] {
        let params = json!({"host":host, "port":65535, "ssl_mode":"required", "ssl_ca":"missing/secret.pem"});
        assert_error(
            &call("ping", params).await,
            -32000,
            "Cannot load TLS certificate",
        );
    }
}

// Inspect the first bytes sent to a disposable loopback peer. It closes without
// completing a handshake, so a probe must never report a successful connection.
async fn first_bytes(mut params: Value) -> [u8; 3] {
    let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
    params["port"] = json!(peer.local_addr().unwrap().port());
    let observe = async {
        let (mut socket, _) = peer.accept().await.unwrap();
        let mut prefix = [0; 3];
        socket.read_exact(&mut prefix).await.unwrap();
        prefix
    };
    let (reply, prefix) = tokio::join!(
        call("test_connection", params),
        timeout(Duration::from_secs(5), observe)
    );
    assert_eq!(reply["error"]["code"], -32000);
    assert!(!reply.to_string().contains("secret"));
    prefix.expect("driver did not connect to the loopback peer")
}

#[tokio::test]
async fn omitted_null_and_blank_modes_start_with_a_tls_handshake() {
    for params in [
        json!({"host":"127.0.0.1"}),
        json!({"host":"127.0.0.1", "ssl_mode":null}),
        json!({"host":"127.0.0.1", "ssl_mode":"  "}),
    ] {
        assert_eq!(&first_bytes(params).await[..2], &[0x16, 0x03]);
    }
}

#[tokio::test]
async fn concurrent_probes_keep_credentials_and_transport_settings_isolated() {
    let secure = json!({"host":"127.0.0.1", "username":"reader", "password":"secret"});
    let local = json!({"host":"localhost", "ssl_mode":"disabled", "ssl_ca":"missing/secret.pem",
                       "ssl_cert":"missing/secret.crt", "ssl_key":"missing/secret.key"});
    let (tls, plain) = tokio::join!(first_bytes(secure), first_bytes(local));
    assert_eq!(&tls[..2], &[0x16, 0x03]);
    assert_eq!(&plain, b"PRI"); // HTTP/2 client preface, not TLS.
}

#[tokio::test]
async fn timed_out_probe_does_not_poison_the_next_connection() {
    let stalled = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let params = json!({"host":"localhost", "port":stalled.local_addr().unwrap().port(), "ssl_mode":"disable"});
    let reply = timeout(Duration::from_secs(8), call("ping", params))
        .await
        .unwrap();
    assert_error(&reply, -32000, "timed out");
    let next = first_bytes(json!({"host":"127.0.0.1", "ssl_mode":"disable"})).await;
    assert_eq!(&next, b"PRI");
}
