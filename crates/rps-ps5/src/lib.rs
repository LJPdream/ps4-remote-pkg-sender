//! PS5 etaHEN TCP JSON client, ported from `src/renderer/plugins/ps5.js`.

use serde_json::{json, Value};
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum Ps5Error {
    #[error("PS5 connection failed at {addr}: {source}")]
    Connect {
        addr: String,
        source: std::io::Error,
    },
    #[error("PS5 connection timed out at {addr}")]
    Timeout { addr: String },
    #[error("PS5 socket error: {0}")]
    Io(String),
    #[error("invalid PS5 response: {0}")]
    Parse(String),
    #[error("PS5 response too large")]
    ResponseTooLarge,
}

#[derive(Debug, Clone)]
pub struct Ps5Client {
    pub host: String,
    pub port: u16,
    pub timeout_ms: u64,
}

impl Ps5Client {
    pub fn new(host: impl Into<String>, port: u16, timeout_ms: u64) -> Self {
        Self {
            host: host.into(),
            port,
            timeout_ms,
        }
    }

    fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub async fn check(&self) -> Result<(), Ps5Error> {
        let addr = self.addr();
        let timeout = Duration::from_millis(self.timeout_ms);
        match tokio::time::timeout(timeout, TcpStream::connect((self.host.as_str(), self.port)))
            .await
        {
            Ok(Ok(_stream)) => Ok(()),
            Ok(Err(source)) => Err(Ps5Error::Connect { addr, source }),
            Err(_) => Err(Ps5Error::Timeout { addr }),
        }
    }

    pub async fn install(&self, url: &str) -> Result<Value, Ps5Error> {
        let payload = build_install_payload(url);
        send_json(&self.host, self.port, self.timeout_ms, &payload).await
    }
}

pub fn build_install_payload(url: &str) -> Value {
    json!({ "url": url })
}

async fn send_json(
    host: &str,
    port: u16,
    timeout_ms: u64,
    payload: &Value,
) -> Result<Value, Ps5Error> {
    let addr = format!("{}:{}", host, port);
    let timeout = Duration::from_millis(timeout_ms);
    let deadline = Instant::now() + timeout;
    let mut stream = match tokio::time::timeout(timeout, TcpStream::connect((host, port))).await {
        Ok(Ok(s)) => s,
        Ok(Err(source)) => return Err(Ps5Error::Connect { addr, source }),
        Err(_) => return Err(Ps5Error::Timeout { addr }),
    };
    let text = serde_json::to_vec(payload).map_err(|e| Ps5Error::Parse(e.to_string()))?;
    if tokio::time::timeout(timeout, stream.write_all(&text))
        .await
        .is_err()
    {
        return Err(Ps5Error::Timeout { addr });
    }
    let _ = stream.flush().await;

    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(Ps5Error::Timeout { addr });
        }
        match tokio::time::timeout(remaining, stream.read(&mut chunk)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(n)) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > MAX_RESPONSE_BYTES {
                    return Err(Ps5Error::ResponseTooLarge);
                }
                if let Ok(v) = serde_json::from_slice::<Value>(&buf) {
                    return Ok(v);
                }
            }
            Ok(Err(e)) => return Err(Ps5Error::Io(e.to_string())),
            Err(_) => return Err(Ps5Error::Timeout { addr }),
        }
    }
    if buf.is_empty() {
        return Err(Ps5Error::Parse("empty response".into()));
    }
    serde_json::from_slice::<Value>(&buf).map_err(|e| Ps5Error::Parse(e.to_string()))
}
