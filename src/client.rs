use crate::error::{INVALID_PARAMS, RpcError};
use crate::models::{Connection, ConnectionParams};
use etcd_client::{Certificate, Channel, Client, ConnectOptions, Identity, TlsOptions};
use serde::Deserialize;
use serde_json::Value;
use std::{error::Error, io::ErrorKind, time::Duration};
use tokio::{fs, io::AsyncReadExt, time::timeout};
use tonic::{Code, transport::Endpoint};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
pub const MAX_RESULT: usize = 2 * 1024 * 1024;
const RANGE_TIMEOUT: RpcError = RpcError(-32000, "etcd range request timed out");
const TIMEOUT: RpcError = RpcError(-32000, "etcd connection check timed out");
const TRANSPORT: RpcError = RpcError(-32000, "Cannot reach etcd endpoint");
const TLS: RpcError = RpcError(
    -32000,
    "TLS verification or handshake failed; check the CA and server name",
);
const CLIENT_CERT: RpcError = RpcError(
    -32000,
    "TLS connection closed; the server may require a client certificate and key",
);
const PEM_ERROR: RpcError = RpcError(-32000, "Cannot load TLS certificate or private key");
const MAX_PEM_BYTES: u64 = 1024 * 1024;

// Tabularis sends filesystem paths. Never include paths, PEM data or server messages in replies.
async fn read_pem(path: &str) -> Result<Vec<u8>, RpcError> {
    let metadata = fs::metadata(path).await.map_err(|_| PEM_ERROR)?;
    if !metadata.is_file() || metadata.len() > MAX_PEM_BYTES {
        return Err(PEM_ERROR);
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .await
        .map_err(|_| PEM_ERROR)?
        .take(MAX_PEM_BYTES + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| PEM_ERROR)?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_PEM_BYTES {
        return Err(PEM_ERROR);
    }
    Ok(bytes)
}

fn connect_error(err: tonic::transport::Error, secure: bool) -> RpcError {
    let mut source = err.source();
    while let Some(cause) = source {
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            match io.kind() {
                ErrorKind::TimedOut => return TIMEOUT,
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof if secure => return TLS,
                _ => return TRANSPORT,
            }
        }
        source = cause.source();
    }
    if secure { TLS } else { TRANSPORT }
}

enum Operation {
    Authenticate,
    Status,
    Range,
}

fn rpc_error(err: etcd_client::Error, op: Operation, connection: &Connection) -> RpcError {
    let etcd_client::Error::GRpcStatus(status) = err else {
        return TRANSPORT;
    };
    // TLS 1.3 can report the server's rejection only on the first RPC, as a
    // transport error or a cancelled HTTP/2 stream. The cause is a hint,
    // not proof: a peer can also close the stream for other reasons.
    if status.source().is_some()
        && connection
            .tls
            .as_ref()
            .is_some_and(|tls| tls.identity.is_none())
        && matches!(
            status.code(),
            Code::Unknown | Code::Unavailable | Code::Internal | Code::Cancelled
        )
    {
        return CLIENT_CERT;
    }
    match status.code() {
        Code::OutOfRange
            if status
                .message()
                .contains("decoded message length too large") =>
        {
            crate::error::TOO_LARGE
        }
        Code::OutOfRange if matches!(op, Operation::Range) => RpcError(
            -32000,
            "etcd revision compacted or unavailable; restart at page 1",
        ),
        Code::ResourceExhausted => {
            RpcError(-32000, "etcd resource limit exceeded; reduce the page size")
        }
        Code::DeadlineExceeded if matches!(op, Operation::Range) => RANGE_TIMEOUT,
        Code::DeadlineExceeded => TIMEOUT,
        Code::Unavailable => TRANSPORT,
        Code::Cancelled => RpcError(
            -32000,
            "etcd request was cancelled or the connection closed",
        ),
        Code::PermissionDenied => RpcError(-32000, "etcd authorization denied"),
        Code::InvalidArgument if status.message() == "etcdserver: user name is empty" => RpcError(
            -32000,
            "etcd authentication required; provide credentials or a client certificate over verified TLS",
        ),
        Code::Unauthenticated => RpcError(-32000, "etcd authentication failed"),
        Code::Unimplemented => RpcError(
            -32000,
            "Server does not support the requested etcd v3 operation",
        ),
        _ if matches!(op, Operation::Authenticate) => {
            RpcError(-32000, "etcd authentication failed")
        }
        _ if matches!(op, Operation::Range) => RpcError(-32000, "etcd range request failed"),
        _ => RpcError(-32000, "etcd status request failed"),
    }
}

async fn connect(connection: &Connection) -> Result<Client, RpcError> {
    let mut endpoint = Endpoint::from_shared(connection.uri.clone())
        .map_err(|_| INVALID_PARAMS)?
        .connect_timeout(CONNECT_TIMEOUT);
    let mut options = ConnectOptions::new();
    if let Some(settings) = &connection.tls {
        let mut tls = TlsOptions::new().domain_name(settings.server_name.clone());
        tls = match &settings.ca {
            Some(path) => tls.ca_certificate(Certificate::from_pem(read_pem(path).await?)),
            None => tls.with_webpki_roots(),
        };
        if let Some((cert, key)) = &settings.identity {
            tls = tls.identity(Identity::from_pem(
                read_pem(cert).await?,
                read_pem(key).await?,
            ));
        }
        endpoint = endpoint.tls_config(tls).map_err(|_| PEM_ERROR)?;
        if let Some((user, password)) = &settings.credentials {
            options = options.with_user(user, password);
        }
    }
    let channel = timeout(CONNECT_TIMEOUT, endpoint.connect())
        .await
        .map_err(|_| TIMEOUT)?
        .map_err(|err| connect_error(err, connection.tls.is_some()))?;
    // Time each RPC explicitly: a transport-level timeout can become gRPC Unknown.
    timeout(
        REQUEST_TIMEOUT,
        Client::from_channel(Channel::Tonic(channel), Some(options)),
    )
    .await
    .map_err(|_| TIMEOUT)?
    .map_err(|err| rpc_error(err, Operation::Authenticate, connection))
}

pub async fn range(
    params: &Value,
    key: Vec<u8>,
    options: etcd_client::GetOptions,
) -> Result<etcd_client::GetResponse, RpcError> {
    let connection = ConnectionParams::deserialize(params)
        .map_err(|_| INVALID_PARAMS)?
        .validate()?;
    timeout(CONNECT_TIMEOUT + REQUEST_TIMEOUT, async {
        let mut kv = connect(&connection)
            .await?
            .kv_client()
            .max_decoding_message_size(MAX_RESULT);
        timeout(REQUEST_TIMEOUT, kv.get(key, Some(options)))
            .await
            .map_err(|_| RANGE_TIMEOUT)?
            .map_err(|err| rpc_error(err, Operation::Range, &connection))
    })
    .await
    .map_err(|_| RANGE_TIMEOUT)?
}

async fn probe(connection: Connection) -> Result<(), RpcError> {
    let mut client = connect(&connection).await?;
    let status = timeout(REQUEST_TIMEOUT, client.status())
        .await
        .map_err(|_| TIMEOUT)?
        .map_err(|err| rpc_error(err, Operation::Status, &connection))?;
    if status.header().is_none() || status.version().is_empty() {
        return Err(RpcError(-32000, "Invalid etcd status response"));
    }
    Ok(())
}

pub async fn check_connection(params: &Value) -> Result<(), RpcError> {
    let connection = ConnectionParams::deserialize(&params["params"])
        .map_err(|_| INVALID_PARAMS)?
        .validate()?;
    timeout(CONNECT_TIMEOUT + REQUEST_TIMEOUT, probe(connection))
        .await
        .map_err(|_| TIMEOUT)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn missing_client_identity_reports_both_http2_close_variants_safely() {
        let params: ConnectionParams =
            serde_json::from_value(serde_json::json!({"host":"localhost"})).unwrap();
        let Ok(connection) = params.validate() else {
            panic!("default mode must allow TLS")
        };
        assert_eq!(connection.uri, "https://localhost:2379");
        for code in [Code::Unknown, Code::Cancelled] {
            let mut status = tonic::Status::new(code, "sensitive server message");
            status.set_source(Arc::new(std::io::Error::from(ErrorKind::BrokenPipe)));
            let error = rpc_error(
                etcd_client::Error::GRpcStatus(status),
                Operation::Status,
                &connection,
            );
            assert_eq!(error.1, CLIENT_CERT.1);
        }
    }
}
