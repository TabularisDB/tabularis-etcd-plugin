use serde::Deserialize;

/// Only deserialize fields the scaffold needs. Never include credentials in errors.
#[derive(Deserialize)]
pub struct ConnectionParams {
    pub host: String,
    pub port: Option<u16>,
}
