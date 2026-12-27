use std::net::SocketAddr;

/// Every setting, read once at the start. A missing or bad one stops the process with its name.
#[derive(Debug)]
pub(crate) struct Config {
    pub(crate) database_url: String,
    pub(crate) listen: SocketAddr,
}

impl Config {
    pub(crate) fn from_env() -> Result<Self, String> {
        let listen = optional("LISTEN").unwrap_or_else(|| "127.0.0.1:8080".to_owned());
        Ok(Self {
            database_url: optional("DATABASE_URL").ok_or("DATABASE_URL is not set")?,
            listen: listen
                .parse()
                .map_err(|error| format!("LISTEN is not an address and port: {error}"))?,
        })
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "this is the one place that reads settings"
)]
fn optional(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}
