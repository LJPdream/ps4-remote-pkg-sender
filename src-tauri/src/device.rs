use async_trait::async_trait;
use rps_config::AppConfig;
use rps_core::PkgItem;
use rps_goldhen::{GoldhenClient, GoldhenInstall};
use rps_ps4::RpiClient;
use rps_ps5::Ps5Client;
use rps_queue::{DeviceApi, DeviceError, TargetApp};
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// DeviceApi backed by the real RPI / etaHEN / GoldHEN clients. Reads the
/// current PS4 configuration on every call so config edits take effect at once.
pub struct RealDevice {
    config: Arc<Mutex<AppConfig>>,
}

impl RealDevice {
    pub fn new(config: Arc<Mutex<AppConfig>>) -> Self {
        Self { config }
    }

    fn snapshot(&self) -> AppConfig {
        self.config
            .lock()
            .map(|c| c.clone())
            .unwrap_or_default()
    }

    fn rpi(&self) -> RpiClient {
        let cfg = self.snapshot();
        let timeout = rps_ps4::effective_timeout_ms(cfg.ps4.timeout);
        RpiClient::new(cfg.ps4.ip, cfg.ps4.port, timeout)
    }

    fn ps5(&self) -> Ps5Client {
        let cfg = self.snapshot();
        let timeout = rps_ps4::effective_timeout_ms(cfg.ps4.timeout);
        Ps5Client::new(cfg.ps4.ip, cfg.ps4.port, timeout)
    }

    fn goldhen(&self) -> GoldhenClient {
        let cfg = self.snapshot();
        let timeout = rps_ps4::effective_timeout_ms(cfg.ps4.timeout);
        GoldhenClient::new(cfg.ps4.ip, cfg.ps4.port, timeout)
    }
}

fn map_ps4_err(e: rps_ps4::Ps4Error) -> DeviceError {
    let code = e.code();
    DeviceError {
        code,
        message: e.to_string(),
    }
}

#[async_trait]
impl DeviceApi for RealDevice {
    async fn install_rpi(&self, url: &str) -> Result<Value, DeviceError> {
        self.rpi().install(url).await.map_err(map_ps4_err)
    }

    async fn resume_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.rpi().resume_task(task_id).await.map_err(map_ps4_err)
    }

    async fn pause_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.rpi().pause_task(task_id).await.map_err(map_ps4_err)
    }

    async fn stop_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.rpi().stop_task(task_id).await.map_err(map_ps4_err)
    }

    async fn unregister_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.rpi()
            .unregister_task(task_id)
            .await
            .map_err(map_ps4_err)
    }

    async fn get_task_progress(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.rpi()
            .get_task_progress(task_id)
            .await
            .map_err(map_ps4_err)
    }

    async fn find_task(&self, content_id: &str) -> Result<Value, DeviceError> {
        self.rpi()
            .find_task(content_id, 6)
            .await
            .map_err(map_ps4_err)
    }

    async fn is_exists(&self, title_id: &str) -> Result<Value, DeviceError> {
        self.rpi()
            .is_exists(title_id)
            .await
            .map_err(map_ps4_err)
    }

    async fn install_ps5(&self, url: &str) -> Result<Value, DeviceError> {
        self.ps5()
            .install(url)
            .await
            .map_err(|e| DeviceError::new(e.to_string()))
    }

    async fn install_goldhen(&self, item: &PkgItem) -> Result<Value, DeviceError> {
        let sfo = &item.sfo;
        let req = GoldhenInstall {
            id: sfo
                .get("CONTENT_ID")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            content_url: item.url.clone().unwrap_or_default(),
            icon_path: item.image.clone().unwrap_or_default(),
            content_name: sfo
                .get("TITLE")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        };
        self.goldhen()
            .install(&req)
            .await
            .map_err(|e| DeviceError::new(e.to_string()))
    }
}

pub fn target_from_config(cfg: &AppConfig) -> TargetApp {
    TargetApp::from_config(&cfg.ps4.app)
}
