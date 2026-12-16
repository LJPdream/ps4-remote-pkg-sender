//! flatZ RPI JSON-over-HTTP client, ported from `src/renderer/plugins/ps4.js`.

use reqwest::header::CONTENT_TYPE;
use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

pub const MIN_TIMEOUT_MS: u64 = 2000;

pub fn effective_timeout_ms(config_ms: u64) -> u64 {
    config_ms.max(MIN_TIMEOUT_MS)
}

pub fn error_code_message(code: i64) -> String {
    match code {
        2157510681 => format!("{} | task doesn't exist (?)", code),
        2157510663 => format!("{} | already installed (?)", code),
        2157510677 => format!("{} | It seems to be installed already", code),
        2157510789 => format!("{} | Not enough storage", code),
        other => other.to_string(),
    }
}

#[derive(Debug, Error)]
pub enum Ps4Error {
    #[error("PS4 request failed: {0}")]
    Transport(String),
    #[error("PS4 HTTP status {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("{message}")]
    Api { code: Option<i64>, message: String },
    #[error("failed to parse PS4 response: {0}")]
    Parse(String),
}

impl Ps4Error {
    pub fn code(&self) -> Option<i64> {
        match self {
            Ps4Error::Api { code, .. } => *code,
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RpiClient {
    host: String,
    port: u16,
    timeout_ms: u64,
    client: reqwest::Client,
}

impl RpiClient {
    pub fn new(host: impl Into<String>, port: u16, timeout_ms: u64) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(timeout_ms))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            host: host.into(),
            port,
            timeout_ms,
            client,
        }
    }

    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}:{}{}", self.host, self.port, path)
    }

    pub async fn post(&self, path: &str, body: &Value) -> Result<Value, Ps4Error> {
        let payload = serde_json::to_string(body).map_err(|e| Ps4Error::Parse(e.to_string()))?;
        let resp = self
            .client
            .post(self.url(path))
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(payload)
            .send()
            .await
            .map_err(|e| Ps4Error::Transport(e.to_string()))?;
        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| Ps4Error::Transport(e.to_string()))?;
        if !status.is_success() {
            return Err(Ps4Error::HttpStatus {
                status: status.as_u16(),
                body: text,
            });
        }
        let value = parse_json_lenient(&text)?;
        let status_fail = value.get("status").and_then(|s| s.as_str()) == Some("fail");
        if status_fail {
            if let Some(code) = value.get("error_code").and_then(|c| c.as_i64()) {
                return Err(Ps4Error::Api {
                    code: Some(code),
                    message: error_code_message(code),
                });
            }
            let message = value
                .get("error")
                .and_then(|e| e.as_str())
                .unwrap_or("PS4 API failed")
                .to_string();
            return Err(Ps4Error::Api {
                code: None,
                message,
            });
        }
        Ok(value)
    }

    pub async fn check(&self) -> Result<Value, Ps4Error> {
        self.is_exists("CUSA000000").await
    }

    pub async fn is_exists(&self, title_id: &str) -> Result<Value, Ps4Error> {
        self.post("/api/is_exists", &serde_json::json!({"title_id": title_id}))
            .await
    }

    pub async fn install(&self, url: &str) -> Result<Value, Ps4Error> {
        self.post(
            "/api/install",
            &serde_json::json!({"type": "direct", "packages": [url]}),
        )
        .await
    }

    pub async fn pause_task(&self, task_id: i64) -> Result<Value, Ps4Error> {
        self.post("/api/pause_task", &serde_json::json!({"task_id": task_id}))
            .await
    }

    pub async fn stop_task(&self, task_id: i64) -> Result<Value, Ps4Error> {
        self.post("/api/stop_task", &serde_json::json!({"task_id": task_id}))
            .await
    }

    pub async fn resume_task(&self, task_id: i64) -> Result<Value, Ps4Error> {
        self.post("/api/resume_task", &serde_json::json!({"task_id": task_id}))
            .await
    }

    pub async fn unregister_task(&self, task_id: i64) -> Result<Value, Ps4Error> {
        self.post(
            "/api/unregister_task",
            &serde_json::json!({"task_id": task_id}),
        )
        .await
    }

    pub async fn get_task_progress(&self, task_id: i64) -> Result<Value, Ps4Error> {
        self.post(
            "/api/get_task_progress",
            &serde_json::json!({"task_id": task_id}),
        )
        .await
    }

    pub async fn find_task(&self, content_id: &str, sub_type: i64) -> Result<Value, Ps4Error> {
        self.post(
            "/api/find_task",
            &serde_json::json!({"content_id": content_id, "sub_type": sub_type}),
        )
        .await
    }
}

fn parse_json_lenient(text: &str) -> Result<Value, Ps4Error> {
    match serde_json::from_str::<Value>(text) {
        Ok(v) => Ok(v),
        Err(_) => json5::from_str::<Value>(text).map_err(|e| Ps4Error::Parse(e.to_string())),
    }
}
