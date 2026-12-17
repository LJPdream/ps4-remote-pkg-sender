use crate::device::RealDevice;
use rps_config::{load_config, AppConfig};
use rps_core::{ByteLruCache, PkgItem};
use rps_queue::{QueueEngine, QueueEvent, QueueSettings, QueueState};
use rps_server::{update_file_lists, RouteTable, RunningServer};
use std::collections::HashSet;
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
    pub base_files: Mutex<Vec<PkgItem>>,
    pub dragged_files: Mutex<Vec<PkgItem>>,
}

impl AppState {
    pub fn config_snapshot(&self) -> AppConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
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

    /// Recompute serving lists + route table from the backend-owned base and
    /// dragged lists and the current queue state, then broadcast to all windows.
    pub fn refresh_file_lists(&self) -> serde_json::Value {
        let cfg = self.config_snapshot();
        let queue_state = self.queue.get_state();
        let base = self
            .base_files
            .lock()
            .map(|f| f.clone())
            .unwrap_or_default();
        let dragged = self
            .dragged_files
            .lock()
            .map(|f| f.clone())
            .unwrap_or_default();
        let (table, dto) = compute_file_lists(
            &base,
            &dragged,
            &queue_state,
            &cfg.server.ip,
            cfg.server.port,
        );
        if let Ok(mut routes) = self.routes.write() {
            *routes = table;
        }
        let _ = self.app.emit("server-files-changed", &dto);
        dto
    }

    /// Persist config, apply it to the queue engine (settings + scanner flag),
    /// refresh route URLs and broadcast config changes to every window.
    pub fn apply_config(&self, config: AppConfig) -> Result<(), String> {
        rps_config::save_config(&self.config_path, &config).map_err(|e| e.to_string())?;
        if let Ok(mut c) = self.config.lock() {
            *c = config.clone();
        }
        self.queue
            .update_settings(queue_settings_from_config(&config));
        self.queue.set_scanner(config.server.enable_queue_scanner);
        self.refresh_file_lists();
        let _ = self.app.emit("config-changed", &self.config_snapshot());
        Ok(())
    }
}

pub fn compute_file_lists(
    base: &[PkgItem],
    dragged: &[PkgItem],
    queue: &QueueState,
    ip: &str,
    port: u16,
) -> (RouteTable, serde_json::Value) {
    let in_queue: HashSet<String> = queue.queue.iter().map(|f| f.path.clone()).collect();
    let installed: HashSet<String> = queue.installed.iter().map(|f| f.path.clone()).collect();
    let update = update_file_lists(
        base.to_vec(),
        dragged.to_vec(),
        ip,
        port,
        &in_queue,
        &installed,
    );
    let dto = serde_json::json!({
        "servingFiles": update.serving_files,
        "draggedServingFiles": update.dragged_serving_files,
        "routes": update.routes,
    });
    (update.table, dto)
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

/// The serving lists/routes only depend on queue/installed membership, not on
/// per-poll progress fields (percentage/rest/logs).
fn queue_lists_signature(snapshot: &QueueState) -> (Vec<String>, Vec<String>) {
    let mut queued: Vec<String> = snapshot.queue.iter().map(|f| f.path.clone()).collect();
    let mut installed: Vec<String> = snapshot.installed.iter().map(|f| f.path.clone()).collect();
    queued.sort();
    installed.sort();
    (queued, installed)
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
        base_files: Mutex::new(Vec::new()),
        dragged_files: Mutex::new(Vec::new()),
    };
    queue.set_scanner(cfg.server.enable_queue_scanner);
    app.manage(state);

    // Forward queue engine events to windows and OS notifications.
    let app_for_events = app.clone();
    let config_for_events = config.clone();
    let mut rx = queue.subscribe();
    tauri::async_runtime::spawn(async move {
        let mut last_lists_signature: Option<(Vec<String>, Vec<String>)> = None;
        loop {
            match rx.recv().await {
                Ok(QueueEvent::Changed(snapshot)) => {
                    let signature = queue_lists_signature(&snapshot);
                    let lists_changed = last_lists_signature.as_ref() != Some(&signature);
                    let _ = app_for_events.emit("queue-changed", &snapshot);
                    if lists_changed {
                        last_lists_signature = Some(signature);
                        if let Some(state) = app_for_events.try_state::<AppState>() {
                            let _ = state.refresh_file_lists();
                        }
                    }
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
    fn compute_file_lists_keeps_base_routes_and_statuses() {
        use rps_core::PkgItem;
        let base = vec![PkgItem {
            name: "a.pkg".into(),
            path: "/games/a.pkg".into(),
            patched_filename: "a.pkg".into(),
            item_type: "local".into(),
            ..Default::default()
        }];
        let mut queue_state = rps_queue::QueueState::default();
        queue_state.queue.push(PkgItem {
            name: "a.pkg".into(),
            path: "/games/a.pkg".into(),
            status: "installing".into(),
            ..Default::default()
        });
        let (table, dto) = compute_file_lists(&base, &[], &queue_state, "192.168.1.10", 8337);
        assert!(table.resolve("/files/a.pkg").is_some());
        assert_eq!(dto["routes"][0], "/hb");
        assert_eq!(
            dto["servingFiles"][0]["url"],
            "http://192.168.1.10:8337/files/a.pkg"
        );
        assert_eq!(dto["servingFiles"][0]["status"], "in queue");
        assert!(dto["draggedServingFiles"].as_array().unwrap().is_empty());

        // A later refresh with empty base + empty dragged must not drop routes
        let (table2, dto2) = compute_file_lists(&[], &[], &queue_state, "192.168.1.10", 8337);
        assert!(table2.resolve("/files/a.pkg").is_none());
        assert_eq!(dto2["routes"].as_array().unwrap().len(), 1);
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

    #[test]
    fn queue_lists_signature_ignores_progress_and_logs() {
        let mut first = QueueState::default();
        first.queue.push(PkgItem {
            path: "/games/a.pkg".into(),
            percentage: 10,
            rest: 100,
            ..Default::default()
        });
        let mut second = first.clone();
        second.queue[0].percentage = 80;
        second.queue[0].rest = 5;
        second.queue[0].status = "installing".into();
        assert_eq!(
            queue_lists_signature(&first),
            queue_lists_signature(&second)
        );

        second.queue.push(PkgItem {
            path: "/games/b.pkg".into(),
            ..Default::default()
        });
        assert_ne!(
            queue_lists_signature(&first),
            queue_lists_signature(&second)
        );
    }
}
