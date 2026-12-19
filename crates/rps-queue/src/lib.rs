//! Rust queue / processing-center engine (decision: Processing Center state
//! machine lives in Rust `rps-queue`, not in frontend timers).

use async_trait::async_trait;
use rps_config::write_json_atomic;
use rps_core::{push_capped, PkgItem, DEFAULT_LOG_LIMIT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

pub const QUEUE_SCANNER_BULK_DELAY_MS: u64 = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetApp {
    Rpi,
    RpiOop,
    Etahen,
    Goldhen,
}

impl TargetApp {
    pub fn from_config(s: &str) -> Self {
        match s {
            "etaHEN" => TargetApp::Etahen,
            "goldhen" => TargetApp::Goldhen,
            "rpiOOP" => TargetApp::RpiOop,
            _ => TargetApp::Rpi,
        }
    }
    pub fn is_ps5(self) -> bool {
        matches!(self, TargetApp::Etahen)
    }
    pub fn is_goldhen(self) -> bool {
        matches!(self, TargetApp::Goldhen)
    }
}

#[derive(Debug, Clone)]
pub struct QueueSettings {
    pub target: TargetApp,
    pub ps4_ip: String,
    pub ps4_port: u16,
    pub timeout_ms: u64,
    pub update_ms: u64,
    pub bulk_delay_ms: u64,
}

impl Default for QueueSettings {
    fn default() -> Self {
        Self {
            target: TargetApp::Rpi,
            ps4_ip: String::new(),
            ps4_port: 12800,
            timeout_ms: 2500,
            update_ms: 2200,
            bulk_delay_ms: QUEUE_SCANNER_BULK_DELAY_MS,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeviceError {
    pub code: Option<i64>,
    pub message: String,
}

impl DeviceError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            code: None,
            message: message.into(),
        }
    }
    pub fn with_code(code: i64, message: impl Into<String>) -> Self {
        Self {
            code: Some(code),
            message: message.into(),
        }
    }
}

#[async_trait]
pub trait DeviceApi: Send + Sync {
    async fn install_rpi(&self, url: &str) -> Result<Value, DeviceError>;
    async fn resume_task(&self, task_id: i64) -> Result<Value, DeviceError>;
    async fn pause_task(&self, task_id: i64) -> Result<Value, DeviceError>;
    async fn stop_task(&self, task_id: i64) -> Result<Value, DeviceError>;
    async fn unregister_task(&self, task_id: i64) -> Result<Value, DeviceError>;
    async fn get_task_progress(&self, task_id: i64) -> Result<Value, DeviceError>;
    async fn find_task(&self, content_id: &str) -> Result<Value, DeviceError>;
    async fn is_exists(&self, title_id: &str) -> Result<Value, DeviceError>;
    async fn install_ps5(&self, url: &str) -> Result<Value, DeviceError>;
    async fn install_goldhen(&self, item: &PkgItem) -> Result<Value, DeviceError>;
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QueueState {
    pub queue: Vec<PkgItem>,
    pub installed: Vec<PkgItem>,
}

#[derive(Debug, Clone)]
pub enum QueueEvent {
    Changed(QueueState),
    Ps4Log {
        time: u64,
        msg: String,
        data: Value,
        kind: String,
    },
    Notification {
        title: String,
        body: String,
    },
}

struct EngineInner {
    device: Arc<dyn DeviceApi>,
    settings: Mutex<QueueSettings>,
    state: Mutex<QueueState>,
    state_path: Option<PathBuf>,
    scanner_enabled: AtomicBool,
    events: broadcast::Sender<QueueEvent>,
    polls: Mutex<HashMap<String, (u64, JoinHandle<()>)>>,
    poll_generation: AtomicU64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PollOutcome {
    Working,
    Finished,
    Failed,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl EngineInner {
    fn log(&self, msg: impl Into<String>, data: Value, kind: &str) {
        let _ = self.events.send(QueueEvent::Ps4Log {
            time: now_ms(),
            msg: msg.into(),
            data,
            kind: kind.to_string(),
        });
    }

    fn emit_changed(&self) {
        if let Ok(st) = self.state.lock() {
            let _ = self.events.send(QueueEvent::Changed(st.clone()));
        }
    }

    fn persist(&self) {
        if let Some(path) = &self.state_path {
            if let Ok(st) = self.state.lock() {
                let _ = write_json_atomic(path, &*st);
            }
        }
    }

    fn abort_poll(&self, path: &str) {
        if let Ok(mut polls) = self.polls.lock() {
            if let Some((_, handle)) = polls.remove(path) {
                handle.abort();
            }
        }
    }

    fn abort_all_polls(&self) {
        if let Ok(mut polls) = self.polls.lock() {
            for (_, (_, handle)) in polls.drain() {
                handle.abort();
            }
        }
    }

    fn find_file(&self, path: &str) -> Option<PkgItem> {
        self.state
            .lock()
            .ok()
            .and_then(|st| st.queue.iter().find(|f| f.path == path).cloned())
    }

    fn update_file<F: FnOnce(&mut PkgItem)>(&self, path: &str, f: F) {
        if let Ok(mut st) = self.state.lock() {
            if let Some(item) = st.queue.iter_mut().find(|x| x.path == path) {
                f(item);
            }
        }
        self.emit_changed();
        self.persist();
    }

    fn apply_progress(&self, path: &str, data: &Value) -> PollOutcome {
        let failed = data.get("status").and_then(|s| s.as_str()) != Some("success");
        if failed {
            self.log("Task Info Fail", data.clone(), "log");
            return PollOutcome::Failed;
        }
        let num = |key: &str| -> f64 {
            data.get(key)
                .and_then(|v| {
                    v.as_f64()
                        .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
                })
                .unwrap_or(0.0)
        };
        let length = num("length").round();
        let transferred = num("transferred").round();
        let rest_sec_total = num("rest_sec_total");
        let preparing = num("preparing_percent");
        let local_copy = num("local_copy_percent");

        if preparing != 100.0 && local_copy != 100.0 && transferred == 0.0 && length == 0.0 {
            self.log(
                format!("ps4 is still preparing {}%", preparing),
                data.clone(),
                "log",
            );
            return PollOutcome::Working;
        }
        if length == 0.0 && transferred == 0.0 {
            self.log(
                "ps4 prepared but still doing some work",
                data.clone(),
                "log",
            );
            return PollOutcome::Working;
        }
        let percent = if length > 0.0 {
            ((transferred * 100.0 / length).round() as u32).min(100)
        } else {
            0
        };
        let is_working = length != transferred;
        let have_rest = rest_sec_total != 0.0;

        if is_working && percent < 100 && have_rest {
            self.log("info", data.clone(), "log");
            if let Ok(mut st) = self.state.lock() {
                if let Some(item) = st.queue.iter_mut().find(|x| x.path == path) {
                    item.percentage = percent;
                    item.rest = rest_sec_total as i64;
                    push_capped(&mut item.logs, data.clone(), DEFAULT_LOG_LIMIT);
                }
            }
            self.emit_changed();
            PollOutcome::Working
        } else {
            let finished_name;
            {
                let mut st = match self.state.lock() {
                    Ok(st) => st,
                    Err(_) => return PollOutcome::Failed,
                };
                let mut finish_name = String::new();
                if let Some(item) = st.queue.iter_mut().find(|x| x.path == path) {
                    item.percentage = 100;
                    item.rest = 0;
                    item.status = "finish".into();
                    item.task = String::new();
                    push_capped(&mut item.logs, data.clone(), DEFAULT_LOG_LIMIT);
                    finish_name = item.name.clone();
                }
                if !finish_name.is_empty() {
                    let mut installed_file =
                        st.queue.iter().find(|x| x.path == path).cloned().unwrap();
                    installed_file.status = "installed".into();
                    if let Some(existing) = st
                        .installed
                        .iter_mut()
                        .find(|f| f.name == installed_file.name)
                    {
                        existing.status = "installed +".into();
                    } else {
                        st.installed.push(installed_file);
                    }
                }
                finished_name = finish_name;
            }
            self.log(format!("{} finished", finished_name), data.clone(), "log");
            if !finished_name.is_empty() {
                let _ = self.events.send(QueueEvent::Notification {
                    title: "Finished".into(),
                    body: format!("{} has finished installing", finished_name),
                });
            }
            self.emit_changed();
            self.persist();
            PollOutcome::Finished
        }
    }

    fn mark_task_error(&self, path: &str) {
        let mut changed = false;
        if let Ok(mut st) = self.state.lock() {
            if let Some(item) = st.queue.iter_mut().find(|x| x.path == path) {
                if item.status == "installing" {
                    item.status = "error".into();
                    changed = true;
                }
            }
        }
        if changed {
            self.emit_changed();
            self.persist();
        }
    }
}

fn spawn_poll(inner: Arc<EngineInner>, path: String, task_id: i64) {
    inner.abort_poll(&path);
    let update_ms = inner
        .settings
        .lock()
        .map(|s| s.update_ms.max(1))
        .unwrap_or(2200);
    let generation = inner.poll_generation.fetch_add(1, Ordering::SeqCst) + 1;
    let inner_clone = inner.clone();
    let path_clone = path.clone();
    let handle = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(update_ms)).await;
            match inner_clone.device.get_task_progress(task_id).await {
                Ok(data) => match inner_clone.apply_progress(&path_clone, &data) {
                    PollOutcome::Working => {}
                    PollOutcome::Finished => {
                        let target = inner_clone
                            .settings
                            .lock()
                            .map(|s| s.target)
                            .unwrap_or(TargetApp::Rpi);
                        if !target.is_ps5() && inner_clone.scanner_enabled.load(Ordering::SeqCst) {
                            let engine = QueueEngine {
                                inner: inner_clone.clone(),
                            };
                            tokio::spawn(async move {
                                let _ = engine.scanner_next().await;
                            });
                        }
                        break;
                    }
                    PollOutcome::Failed => {
                        inner_clone.mark_task_error(&path_clone);
                        break;
                    }
                },
                Err(e) => {
                    inner_clone.log(
                        format!("Task progress failed: {}", e.message),
                        json!({"error_code": e.code}),
                        "log",
                    );
                    inner_clone.mark_task_error(&path_clone);
                    break;
                }
            }
        }
        if let Ok(mut polls) = inner_clone.polls.lock() {
            if polls.get(&path_clone).map(|(g, _)| *g) == Some(generation) {
                polls.remove(&path_clone);
            }
        }
    });
    if let Ok(mut polls) = inner.polls.lock() {
        polls.insert(path, (generation, handle));
    }
}

#[derive(Clone)]
pub struct QueueEngine {
    inner: Arc<EngineInner>,
}

impl QueueEngine {
    pub fn new(
        device: Arc<dyn DeviceApi>,
        settings: QueueSettings,
        state_path: Option<PathBuf>,
    ) -> Self {
        let mut state = QueueState::default();
        if let Some(path) = &state_path {
            if let Ok(raw) = std::fs::read_to_string(path) {
                if let Ok(mut loaded) = serde_json::from_str::<QueueState>(&raw) {
                    // Ruling: stale `installing` tasks from a previous process are
                    // reset to `in queue` with an empty task id so they can be
                    // restarted; pause/stop keep their task id for resume.
                    for item in &mut loaded.queue {
                        if item.status == "installing" {
                            item.status = "in queue".into();
                            item.task.clear();
                        }
                    }
                    state = loaded;
                }
            }
        }
        let (events, _) = broadcast::channel(256);
        Self {
            inner: Arc::new(EngineInner {
                device,
                settings: Mutex::new(settings),
                state: Mutex::new(state),
                state_path,
                scanner_enabled: AtomicBool::new(false),
                events,
                polls: Mutex::new(HashMap::new()),
                poll_generation: AtomicU64::new(0),
            }),
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<QueueEvent> {
        self.inner.events.subscribe()
    }

    pub fn update_settings(&self, settings: QueueSettings) {
        if let Ok(mut s) = self.inner.settings.lock() {
            *s = settings;
        }
    }

    pub fn get_state(&self) -> QueueState {
        self.inner
            .state
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    fn task_id_of(&self, file: &PkgItem) -> Result<i64, DeviceError> {
        let stored = self
            .inner
            .find_file(&file.path)
            .unwrap_or_else(|| file.clone());
        stored
            .task
            .parse::<i64>()
            .map_err(|_| DeviceError::new(format!("No task id for {}", stored.name)))
    }

    pub async fn add(&self, mut file: PkgItem) {
        if matches!(
            file.status.as_str(),
            "" | "n/a" | "Dragged" | "url" | "serving" | "remote"
        ) {
            file.status = "in queue".into();
        }
        if let Ok(mut st) = self.inner.state.lock() {
            if let Some(existing) = st.queue.iter_mut().find(|f| f.path == file.path) {
                *existing = file;
            } else {
                st.queue.push(file);
            }
        }
        self.inner.emit_changed();
        self.inner.persist();
    }

    pub async fn remove(&self, file: &PkgItem) {
        self.inner.abort_poll(&file.path);
        if let Ok(mut st) = self.inner.state.lock() {
            st.queue.retain(|f| f.path != file.path);
        }
        self.inner.emit_changed();
        self.inner.persist();
    }

    pub async fn start(&self, file: &PkgItem) -> Result<Option<Value>, DeviceError> {
        let inner = &self.inner;
        if self.inner.find_file(&file.path).is_none() {
            self.add(file.clone()).await;
        }
        let stored = inner.find_file(&file.path).unwrap_or_else(|| file.clone());
        let target = inner
            .settings
            .lock()
            .map(|s| s.target)
            .unwrap_or(TargetApp::Rpi);

        match target {
            TargetApp::Etahen => {
                let url = stored.url.clone().ok_or_else(|| {
                    DeviceError::new(format!("Can't find file URL for {}", stored.name))
                })?;
                inner.log(
                    format!("{} install request", stored.name),
                    Value::Null,
                    "log",
                );
                match inner.device.install_ps5(&url).await {
                    Ok(data) => {
                        inner.log(
                            format!("{} install response", stored.name),
                            data.clone(),
                            "log",
                        );
                        if data.get("res").is_some() {
                            inner.update_file(&stored.path, |f| {
                                f.status = "Sent to PS5".into();
                            });
                            if let Some(res) = data.get("res").and_then(|v| v.as_i64()) {
                                if res == 0 {
                                    inner.log(
                                        format!("{} install request successfull", stored.name),
                                        stored
                                            .url
                                            .clone()
                                            .map(Value::String)
                                            .unwrap_or(Value::Null),
                                        "log",
                                    );
                                } else if res == -2135809020 {
                                    inner.log(
                                        format!("{} file at URL not found", stored.name),
                                        stored
                                            .url
                                            .clone()
                                            .map(Value::String)
                                            .unwrap_or(Value::Null),
                                        "error",
                                    );
                                } else {
                                    inner.log(
                                        format!("response code {}", res),
                                        data.clone(),
                                        "log",
                                    );
                                }
                            }
                        } else {
                            inner.log("unknown response", data.clone(), "log");
                        }
                        Ok(Some(data))
                    }
                    Err(e) => {
                        inner.log(
                            format!("{} install error: {}", stored.name, e.message),
                            json!({"error_code": e.code}),
                            "error",
                        );
                        Err(e)
                    }
                }
            }
            TargetApp::Goldhen => match inner.device.install_goldhen(&stored).await {
                Ok(data) => {
                    inner.log("GoldHEN Request Done", data, "log");
                    Ok(None)
                }
                Err(e) => {
                    inner.log(
                        format!("GoldHEN Error: {}", e.message),
                        json!({"error_code": e.code}),
                        "error",
                    );
                    Err(e)
                }
            },
            TargetApp::Rpi | TargetApp::RpiOop => {
                if !stored.task.is_empty() && (stored.status == "pause" || stored.status == "stop")
                {
                    return self.resume(file).await.map(|_| None);
                }
                let url = stored.url.clone().ok_or_else(|| {
                    DeviceError::new(format!("Can't find file URL for {}", stored.name))
                })?;
                inner.log(
                    format!("{} prepare start installing", stored.name),
                    serde_json::to_value(&stored).unwrap_or(Value::Null),
                    "log",
                );
                inner.log(
                    "Install Request",
                    json!({"type": "direct", "packages": [url]}),
                    "log",
                );
                match inner.device.install_rpi(&url).await {
                    Ok(data) => {
                        inner.log(format!("{} install", stored.name), data.clone(), "log");
                        if data.get("status").and_then(|v| v.as_str()) == Some("success") {
                            let task_id = data
                                .get("task_id")
                                .and_then(|v| {
                                    v.as_i64()
                                        .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
                                })
                                .unwrap_or(0);
                            inner.update_file(&stored.path, |f| {
                                f.task = task_id.to_string();
                                f.status = "installing".into();
                                f.percentage = 0;
                                f.rest = 0;
                            });
                            let _ = inner.events.send(QueueEvent::Notification {
                                title: "Installing".into(),
                                body: format!("{} is being installed", stored.name),
                            });
                            spawn_poll(inner.clone(), stored.path.clone(), task_id);
                            inner.log(
                                format!(
                                    "{} has been started installing with Task ID {}",
                                    stored.name, task_id
                                ),
                                data.clone(),
                                "log",
                            );
                            Ok(None)
                        } else {
                            inner.log(
                                format!("{} error on install", stored.name),
                                data.clone(),
                                "error",
                            );
                            Ok(None)
                        }
                    }
                    Err(e) => {
                        inner.log(
                            format!("{} install error: {}", stored.name, e.message),
                            json!({"error_code": e.code}),
                            "error",
                        );
                        if e.code == Some(2157510677) {
                            inner.update_file(&stored.path, |f| {
                                f.status = "exists".into();
                            });
                            let _ = Box::pin(self.scanner_next()).await;
                        }
                        Err(e)
                    }
                }
            }
        }
    }

    pub async fn pause(&self, file: &PkgItem) -> Result<(), DeviceError> {
        let task_id = self.task_id_of(file)?;
        let inner = &self.inner;
        let data = inner.device.pause_task(task_id).await?;
        inner.abort_poll(&file.path);
        inner.update_file(&file.path, |f| f.status = "pause".into());
        inner.log(
            format!("{} pause Task ID {}", file.name, task_id),
            data,
            "log",
        );
        Ok(())
    }

    pub async fn stop(&self, file: &PkgItem) -> Result<(), DeviceError> {
        let task_id = self.task_id_of(file)?;
        let inner = &self.inner;
        let data = inner.device.stop_task(task_id).await?;
        inner.abort_poll(&file.path);
        inner.update_file(&file.path, |f| f.status = "stop".into());
        inner.log(
            format!("{} stop Task ID {}", file.name, task_id),
            data,
            "log",
        );
        Ok(())
    }

    pub async fn resume(&self, file: &PkgItem) -> Result<(), DeviceError> {
        let task_id = self.task_id_of(file)?;
        let inner = &self.inner;
        let data = inner.device.resume_task(task_id).await?;
        inner.log(
            format!("{} resume Task ID {}", file.name, task_id),
            data.clone(),
            "log",
        );
        if data.get("status").and_then(|v| v.as_str()) == Some("success") {
            inner.update_file(&file.path, |f| f.status = "installing".into());
            spawn_poll(inner.clone(), file.path.clone(), task_id);
        }
        Ok(())
    }

    pub async fn unregister(&self, file: &PkgItem) -> Result<(), DeviceError> {
        let task_id = self.task_id_of(file)?;
        let inner = &self.inner;
        let data = inner.device.unregister_task(task_id).await?;
        inner.abort_poll(&file.path);
        inner.log(format!("{} remove", file.name), data, "log");
        Ok(())
    }

    pub async fn is_installed(&self, file: &PkgItem) -> Result<Value, DeviceError> {
        let target = self
            .inner
            .settings
            .lock()
            .map(|s| s.target)
            .unwrap_or(TargetApp::Rpi);
        if target.is_ps5() {
            return Err(DeviceError::new("isInstalled not implemented for PS5"));
        }
        self.inner.device.is_exists(&file.cusa).await
    }

    pub async fn find(&self, file: &PkgItem) -> Result<Value, DeviceError> {
        self.inner.device.find_task(&file.patched_filename).await
    }

    pub async fn fetch_task_info(&self, file: &PkgItem) -> Result<Value, DeviceError> {
        let task_id = self.task_id_of(file)?;
        self.inner.device.get_task_progress(task_id).await
    }

    pub async fn reset_all(&self) {
        self.inner.abort_all_polls();
        if let Ok(mut st) = self.inner.state.lock() {
            *st = QueueState::default();
        }
        self.inner.emit_changed();
        self.inner.persist();
    }

    pub async fn reset_installed(&self) {
        if let Ok(mut st) = self.inner.state.lock() {
            st.installed.clear();
            for item in &mut st.queue {
                if item.status == "installed" || item.status == "Sent to PS5" {
                    item.status = "in queue".into();
                }
            }
        }
        self.inner.emit_changed();
        self.inner.persist();
    }

    pub async fn clear_finished(&self) {
        if let Ok(mut st) = self.inner.state.lock() {
            st.queue
                .retain(|f| f.status != "finish" && f.status != "Sent to PS5");
        }
        self.inner.emit_changed();
        self.inner.persist();
    }

    pub fn set_scanner(&self, enabled: bool) {
        self.inner.scanner_enabled.store(enabled, Ordering::SeqCst);
    }

    pub async fn scanner_next(&self) -> Result<(), DeviceError> {
        let target = self
            .inner
            .settings
            .lock()
            .map(|s| s.target)
            .unwrap_or(TargetApp::Rpi);
        let bulk_delay = self
            .inner
            .settings
            .lock()
            .map(|s| s.bulk_delay_ms)
            .unwrap_or(QUEUE_SCANNER_BULK_DELAY_MS);
        let in_queue: Vec<PkgItem> = self
            .inner
            .state
            .lock()
            .map(|st| {
                st.queue
                    .iter()
                    .filter(|f| f.status == "in queue")
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        if in_queue.is_empty() {
            return Ok(());
        }
        if target.is_ps5() {
            let total = in_queue.len();
            for (i, file) in in_queue.iter().enumerate() {
                let _ = self.start(file).await;
                if i + 1 < total && bulk_delay > 0 {
                    tokio::time::sleep(Duration::from_millis(bulk_delay)).await;
                }
            }
            let _ = self.inner.events.send(QueueEvent::Notification {
                title: "Queue finished".into(),
                body: format!("{} files sent to PS5", total),
            });
            Ok(())
        } else {
            self.start(&in_queue[0]).await.map(|_| ())
        }
    }
}
