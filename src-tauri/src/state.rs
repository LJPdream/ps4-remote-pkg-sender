use crate::device::RealDevice;
use rps_config::{load_config, AppConfig};
use rps_core::ByteLruCache;
use rps_queue::{QueueEngine, QueueEvent, QueueSettings};
use rps_server::{RouteTable, RunningServer};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatusDto {
    pub status: String,
    pub ip: String,
    pub port: u16,
    pub error: Option<String>,
}

impl ServerStatusDto {
    pub fn stopped() -> Self {
        Self {
            status: "stopped".into(),
            ip: String::new(),
            port: 0,
            error: None,
        }
    }
}

pub struct AppState {
    pub app: AppHandle,
    pub config_path: PathBuf,
    pub config: Arc<Mutex<AppConfig>>,
    pub queue: QueueEngine,
    pub routes: Arc<RwLock<RouteTable>>,
    pub icon_cache: Arc<Mutex<ByteLruCache>>,
    pub server: Mutex<Option<RunningServer>>,
    pub server_status: Mutex<ServerStatusDto>,
}

impl AppState {
    pub fn config_snapshot(&self) -> AppConfig {
        self.config
            .lock()
            .map(|c| c.clone())
            .unwrap_or_default()
    }

    pub fn queue_settings(&self) -> QueueSettings {
        queue_settings_from_config(&self.config_snapshot())
    }

    pub fn sync_queue_settings(&self) {
        self.queue.update_settings(self.queue_settings());
    }

    pub fn set_server_status(&self, dto: ServerStatusDto) {
        if let Ok(mut st) = self.server_status.lock() {
            *st = dto.clone();
        }
        let _ = self.app.emit("server-status", &dto);
    }
}

pub fn queue_settings_from_config(cfg: &AppConfig) -> QueueSettings {
    QueueSettings {
        target: crate::device::target_from_config(cfg),
        ps4_ip: cfg.ps4.ip.clone(),
        ps4_port: cfg.ps4.port,
        timeout_ms: rps_ps4::effective_timeout_ms(cfg.ps4.timeout),
        update_ms: cfg.ps4.update.max(1),
        bulk_delay_ms: rps_queue::QUEUE_SCANNER_BULK_DELAY_MS,
    }
}

pub fn setup_state(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let config_dir = app.path().app_config_dir()?;
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&config_dir)?;
    std::fs::create_dir_all(&data_dir)?;
    let config_path = config_dir.join("config.json");
    let cfg = load_config(&config_path);
    let config = Arc::new(Mutex::new(cfg.clone()));

    let device = Arc::new(RealDevice::new(config.clone()));
    let queue = QueueEngine::new(
        device,
        queue_settings_from_config(&cfg),
        Some(data_dir.join("queue.json")),
    );

    let state = AppState {
        app: app.clone(),
        config_path,
        config: config.clone(),
        queue: queue.clone(),
        routes: Arc::new(RwLock::new(RouteTable::new())),
        icon_cache: Arc::new(Mutex::new(ByteLruCache::default())),
        server: Mutex::new(None),
        server_status: Mutex::new(ServerStatusDto::stopped()),
    };
    app.manage(state);

    // Forward queue engine events to windows and OS notifications.
    let app_for_events = app.clone();
    let config_for_events = config.clone();
    let mut rx = queue.subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(QueueEvent::Changed(snapshot)) => {
                    let _ = app_for_events.emit("queue-changed", &snapshot);
                }
                Ok(QueueEvent::Ps4Log {
                    time,
                    msg,
                    data,
                    kind,
                }) => {
                    let _ = app_for_events.emit(
                        "ps4-log",
                        serde_json::json!({"time": time, "msg": msg, "data": data, "type": kind}),
                    );
                }
                Ok(QueueEvent::Notification { title, body }) => {
                    let enabled = config_for_events
                        .lock()
                        .map(|c| c.enable_system_notifications)
                        .unwrap_or(false);
                    if enabled {
                        use tauri_plugin_notification::NotificationExt;
                        let _ = app_for_events
                            .notification()
                            .builder()
                            .title(title)
                            .body(body)
                            .show();
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rps_config::AppConfig;
    use rps_queue::TargetApp;

    #[test]
    fn queue_settings_follow_ps4_config_with_min_timeout() {
        let mut cfg = AppConfig::default();
        cfg.ps4.app = "etaHEN".into();
        cfg.ps4.ip = "192.168.1.42".into();
        cfg.ps4.port = 9090;
        cfg.ps4.timeout = 1000;
        cfg.ps4.update = 1500;
        let s = queue_settings_from_config(&cfg);
        assert_eq!(s.target, TargetApp::Etahen);
        assert_eq!(s.ps4_ip, "192.168.1.42");
        assert_eq!(s.ps4_port, 9090);
        assert_eq!(s.timeout_ms, 2000);
        assert_eq!(s.update_ms, 1500);
        assert_eq!(s.bulk_delay_ms, 2000);
    }

    #[test]
    fn queue_settings_map_rpi_oop_and_goldhen_targets() {
        let mut cfg = AppConfig::default();
        cfg.ps4.app = "rpiOOP".into();
        assert_eq!(queue_settings_from_config(&cfg).target, TargetApp::RpiOop);
        cfg.ps4.app = "goldhen".into();
        assert_eq!(queue_settings_from_config(&cfg).target, TargetApp::Goldhen);
        cfg.ps4.app = "rpi".into();
        assert_eq!(queue_settings_from_config(&cfg).target, TargetApp::Rpi);
    }
}
