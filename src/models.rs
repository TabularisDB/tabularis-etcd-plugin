use crate::error::{INVALID_PARAMS, RpcError};
use serde::Deserialize;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Deserialize)]
pub struct ConnectionParams {
    host: String,
    port: Option<u16>,
    username: Option<String>,
    password: Option<String>,
    ssl_mode: Option<String>,
    ssl_ca: Option<String>,
    ssl_cert: Option<String>,
    ssl_key: Option<String>,
}

pub struct Connection {
    pub uri: String,
    pub tls: Option<TlsSettings>,
}

// Credentials are only representable on a verified TLS connection.
pub struct TlsSettings {
    pub server_name: String,
    pub ca: Option<String>,
    pub identity: Option<(String, String)>,
    pub credentials: Option<(String, String)>,
}

fn nonempty(value: Option<String>) -> Option<String> {
    value.filter(|s| !s.is_empty())
}

fn pair(
    a: Option<String>,
    b: Option<String>,
    message: &'static str,
) -> Result<Option<(String, String)>, RpcError> {
    match (nonempty(a), nonempty(b)) {
        (None, None) => Ok(None),
        (Some(a), Some(b)) => Ok(Some((a, b))),
        _ => Err(RpcError(-32602, message)),
    }
}

fn valid_dns_name(host: &str) -> bool {
    host.len() <= 253
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
}

impl ConnectionParams {
    pub fn validate(self) -> Result<Connection, RpcError> {
        let host = self.host.trim();
        let port = self.port.unwrap_or(2379);
        if host.is_empty() || port == 0 {
            return Err(INVALID_PARAMS);
        }
        let ip = if let Some(inner) = host.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            Some(IpAddr::V6(
                inner.parse::<Ipv6Addr>().map_err(|_| INVALID_PARAMS)?,
            ))
        } else {
            host.parse::<IpAddr>().ok()
        };
        match self.ssl_mode.as_deref().map(str::trim) {
            Some("disable" | "disabled") => {
                // Tabularis retains hidden TLS paths after switching to Disabled.
                // Discard those paths without opening them. Never discard login credentials.
                let local = if host.eq_ignore_ascii_case("localhost") {
                    Some(IpAddr::V4(Ipv4Addr::LOCALHOST))
                } else {
                    ip.filter(IpAddr::is_loopback)
                };
                let error = || {
                    RpcError(
                        -32000,
                        "Plaintext requires anonymous loopback access; use verified TLS for remote hosts or credentials",
                    )
                };
                let address = std::net::SocketAddr::new(local.ok_or_else(error)?, port);
                if nonempty(self.username).is_some() || nonempty(self.password).is_some() {
                    return Err(error());
                }
                return Ok(Connection {
                    uri: format!("http://{address}"),
                    tls: None,
                });
            }
            // A fresh form shows Required but may omit the field entirely.
            None
            | Some(
                "" | "require" | "required" | "verify_ca" | "verify-ca" | "verify_identity"
                | "verify-full" | "verify-identity",
            ) => {}
            _ => {
                return Err(RpcError(
                    -32000,
                    "Select verified TLS or explicitly disable TLS for anonymous loopback development",
                ));
            }
        }
        let (authority, server_name) = match ip {
            Some(ip) => (
                std::net::SocketAddr::new(ip, port).to_string(),
                ip.to_string(),
            ),
            None if valid_dns_name(host) => (format!("{host}:{port}"), host.to_owned()),
            None => return Err(INVALID_PARAMS),
        };
        Ok(Connection {
            uri: format!("https://{authority}"),
            tls: Some(TlsSettings {
                server_name,
                ca: nonempty(self.ssl_ca),
                identity: pair(
                    self.ssl_cert,
                    self.ssl_key,
                    "Provide both TLS client certificate and key",
                )?,
                credentials: pair(
                    self.username,
                    self.password,
                    "Provide both etcd username and password",
                )?,
            }),
        })
    }
}
