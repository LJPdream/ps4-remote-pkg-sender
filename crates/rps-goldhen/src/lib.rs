//! PS4 GoldHEN embedded RPI TCP JSON client, ported from
//! `src/renderer/plugins/ps4_goldhen.js`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum GoldhenError {
    #[error("PS4 connection failed at {addr}: {source}")]
    Connect {
        addr: String,
        source: std::io::Error,
    },
    #[error("PS4 connection timed out at {addr}")]
    Timeout { addr: String },
    #[error("PS4 socket error: {0}")]
    Io(String),
    #[error("invalid PS4 response: {0}")]
    Parse(String),
    #[error("PS4 response too large")]
    ResponseTooLarge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoldhenInstall {
    pub id: String,
    pub content_url: String,
    pub icon_path: String,
    pub content_name: String,
}

#[derive(Debug, Clone)]
pub struct GoldhenClient {
    pub host: String,
    pub port: u16,
    pub timeout_ms: u64,
}

impl GoldhenClient {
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

    pub async fn check(&self) -> Result<(), GoldhenError> {
        let addr = self.addr();
        let timeout = Duration::from_millis(self.timeout_ms);
        match tokio::time::timeout(timeout, TcpStream::connect((self.host.as_str(), self.port)))
            .await
        {
            Ok(Ok(_stream)) => Ok(()),
            Ok(Err(source)) => Err(GoldhenError::Connect { addr, source }),
            Err(_) => Err(GoldhenError::Timeout { addr }),
        }
    }

    pub async fn install(&self, req: &GoldhenInstall) -> Result<Value, GoldhenError> {
        let payload = Self::build_install_payload(req);
        send_json(&self.host, self.port, self.timeout_ms, &payload).await
    }

    pub fn build_install_payload(req: &GoldhenInstall) -> Value {
        serde_json::to_value(req).unwrap_or(Value::Null)
    }
}

async fn send_json(
    host: &str,
    port: u16,
    timeout_ms: u64,
    payload: &Value,
) -> Result<Value, GoldhenError> {
    let addr = format!("{}:{}", host, port);
    let timeout = Duration::from_millis(timeout_ms);
    let deadline = Instant::now() + timeout;
    let mut stream = match tokio::time::timeout(timeout, TcpStream::connect((host, port))).await {
        Ok(Ok(s)) => s,
        Ok(Err(source)) => return Err(GoldhenError::Connect { addr, source }),
        Err(_) => return Err(GoldhenError::Timeout { addr }),
    };
    let text = serde_json::to_vec(payload).map_err(|e| GoldhenError::Parse(e.to_string()))?;
    if tokio::time::timeout(timeout, stream.write_all(&text))
        .await
        .is_err()
    {
        return Err(GoldhenError::Timeout { addr });
    }
    let _ = stream.flush().await;

    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(GoldhenError::Timeout { addr });
        }
        match tokio::time::timeout(remaining, stream.read(&mut chunk)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(n)) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > MAX_RESPONSE_BYTES {
                    return Err(GoldhenError::ResponseTooLarge);
                }
                if let Ok(v) = serde_json::from_slice::<Value>(&buf) {
                    return Ok(v);
                }
            }
            Ok(Err(e)) => return Err(GoldhenError::Io(e.to_string())),
            Err(_) => return Err(GoldhenError::Timeout { addr }),
        }
    }
    if buf.is_empty() {
        return Err(GoldhenError::Parse("empty response".into()));
    }
    serde_json::from_slice::<Value>(&buf).map_err(|e| GoldhenError::Parse(e.to_string()))
}
