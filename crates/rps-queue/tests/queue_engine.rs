use async_trait::async_trait;
use rps_core::PkgItem;
use rps_queue::*;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rps-queue-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("queue.json")
}

struct MockDevice {
    state: Mutex<MockState>,
}

#[derive(Default)]
struct MockState {
    calls: Vec<String>,
    install_rpi: VecDeque<Result<Value, DeviceError>>,
    progress: VecDeque<Result<Value, DeviceError>>,
    pause: VecDeque<Result<Value, DeviceError>>,
    stop: VecDeque<Result<Value, DeviceError>>,
    resume: VecDeque<Result<Value, DeviceError>>,
    ps5_install: VecDeque<Result<Value, DeviceError>>,
    goldhen: VecDeque<Result<Value, DeviceError>>,
    exists: VecDeque<Result<Value, DeviceError>>,
    find: VecDeque<Result<Value, DeviceError>>,
}

impl MockDevice {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(MockState::default()),
        })
    }
    fn push_install_rpi(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().install_rpi.push_back(r);
    }
    fn push_progress(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().progress.push_back(r);
    }
    fn push_pause(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().pause.push_back(r);
    }
    fn push_resume(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().resume.push_back(r);
    }
    fn push_ps5(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().ps5_install.push_back(r);
    }
    fn push_goldhen(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().goldhen.push_back(r);
    }
    fn push_exists(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().exists.push_back(r);
    }
    fn push_find(&self, r: Result<Value, DeviceError>) {
        self.state.lock().unwrap().find.push_back(r);
    }
    fn calls(&self) -> Vec<String> {
        self.state.lock().unwrap().calls.clone()
    }
    fn record(&self, call: String) {
        self.state.lock().unwrap().calls.push(call);
    }
}

fn ok_or_default(
    q: &mut VecDeque<Result<Value, DeviceError>>,
    default: Value,
) -> Result<Value, DeviceError> {
    q.pop_front().unwrap_or(Ok(default))
}

#[async_trait]
impl DeviceApi for MockDevice {
    async fn install_rpi(&self, url: &str) -> Result<Value, DeviceError> {
        self.record(format!("install_rpi:{}", url));
        let mut st = self.state.lock().unwrap();
        let d = json!({"status": "success", "task_id": 1});
        ok_or_default(&mut st.install_rpi, d)
    }
    async fn resume_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.record(format!("resume_task:{}", task_id));
        let mut st = self.state.lock().unwrap();
        let d = json!({"status": "success"});
        ok_or_default(&mut st.resume, d)
    }
    async fn pause_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.record(format!("pause_task:{}", task_id));
        let mut st = self.state.lock().unwrap();
        let d = json!({"status": "success"});
        ok_or_default(&mut st.pause, d)
    }
    async fn stop_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.record(format!("stop_task:{}", task_id));
        let mut st = self.state.lock().unwrap();
        let d = json!({"status": "success"});
        ok_or_default(&mut st.stop, d)
    }
    async fn unregister_task(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.record(format!("unregister_task:{}", task_id));
        Ok(json!({"status": "success"}))
    }
    async fn get_task_progress(&self, task_id: i64) -> Result<Value, DeviceError> {
        self.record(format!("get_task_progress:{}", task_id));
        let mut st = self.state.lock().unwrap();
        let d = json!({"status": "success", "transferred": 0, "length": 0, "rest_sec_total": 0, "preparing_percent": 0, "local_copy_percent": 0});
        ok_or_default(&mut st.progress, d)
    }
    async fn find_task(&self, content_id: &str) -> Result<Value, DeviceError> {
        self.record(format!("find_task:{}", content_id));
        let mut st = self.state.lock().unwrap();
        let d = json!({"status": "success", "task_id": 9});
        ok_or_default(&mut st.find, d)
    }
    async fn is_exists(&self, title_id: &str) -> Result<Value, DeviceError> {
        self.record(format!("is_exists:{}", title_id));
        let mut st = self.state.lock().unwrap();
        let d = json!({"exists": "true", "size": "12345"});
        ok_or_default(&mut st.exists, d)
    }
    async fn install_ps5(&self, url: &str) -> Result<Value, DeviceError> {
        self.record(format!("install_ps5:{}", url));
        let mut st = self.state.lock().unwrap();
        let d = json!({"res": 0});
        ok_or_default(&mut st.ps5_install, d)
    }
    async fn install_goldhen(&self, item: &PkgItem) -> Result<Value, DeviceError> {
        self.record(format!(
            "install_goldhen:{}",
            item.sfo
                .get("CONTENT_ID")
                .and_then(|v| v.as_str())
                .unwrap_or("")
        ));
        let mut st = self.state.lock().unwrap();
        let d = json!({"res": 0});
        ok_or_default(&mut st.goldhen, d)
    }
}

fn test_settings(target: TargetApp, update_ms: u64, bulk_delay_ms: u64) -> QueueSettings {
    QueueSettings {
        target,
        ps4_ip: "127.0.0.1".into(),
        ps4_port: 12800,
        timeout_ms: 2000,
        update_ms,
        bulk_delay_ms,
    }
}

fn sample(name: &str, path: &str, url: &str) -> PkgItem {
    PkgItem {
        name: name.into(),
        status: "in queue".into(),
        path: path.into(),
        url: Some(url.into()),
        item_type: "local".into(),
        patched_filename: name.into(),
        cusa: "CUSA10001".into(),
        sfo: json!({"CONTENT_ID": "UP0001-CUSA10001_00-TEST", "TITLE": "Game"}),
        ..Default::default()
    }
}

async fn wait_for<F: Fn() -> bool>(f: F) {
    let start = Instant::now();
    while !f() {
        if start.elapsed() > Duration::from_secs(2) {
            panic!("timeout waiting for condition");
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[tokio::test]
async fn rpi_install_polls_progress_to_finish_and_persists() {
    let path = temp_path();
    let dev = MockDevice::new();
    dev.push_install_rpi(Ok(
        json!({"status": "success", "task_id": 1001, "title": "T"}),
    ));
    dev.push_progress(Ok(json!({
        "status": "success", "transferred": 50, "length": 100,
        "rest_sec_total": 5, "preparing_percent": 100, "local_copy_percent": 100
    })));
    dev.push_progress(Ok(json!({
        "status": "success", "transferred": 100, "length": 100,
        "rest_sec_total": 0, "preparing_percent": 100, "local_copy_percent": 100
    })));

    let engine = QueueEngine::new(
        dev.clone(),
        test_settings(TargetApp::Rpi, 10, 5),
        Some(path.clone()),
    );
    let mut rx = engine.subscribe();
    let file = sample(
        "a.pkg",
        "/games/a.pkg",
        "http://192.168.1.2:8337/files/a.pkg",
    );
    engine.add(file.clone()).await;
    engine.start(&file).await.unwrap();

    let st = engine.get_state();
    assert_eq!(st.queue[0].status, "installing");
    assert_eq!(st.queue[0].task, "1001");

    wait_for(|| {
        engine
            .get_state()
            .queue
            .iter()
            .all(|f| f.status == "finish")
    })
    .await;
    let st = engine.get_state();
    assert_eq!(st.queue[0].percentage, 100);
    assert_eq!(st.queue[0].rest, 0);
    assert_eq!(st.queue[0].task, "");
    assert!(st.installed.iter().any(|f| f.path == "/games/a.pkg"));
    assert!(!st.queue[0].logs.is_empty());

    let mut saw_log = false;
    let mut saw_notification = false;
    while let Ok(ev) = rx.try_recv() {
        match ev {
            QueueEvent::Ps4Log { .. } => saw_log = true,
            QueueEvent::Notification { .. } => saw_notification = true,
            QueueEvent::Changed(_) => {}
        }
    }
    assert!(saw_log, "expected ps4 log event");
    assert!(saw_notification, "expected notification event");

    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(raw.contains("finish"), "persisted: {}", raw);
    let calls = dev.calls();
    assert!(calls.contains(&"install_rpi:http://192.168.1.2:8337/files/a.pkg".to_string()));
    assert!(calls.contains(&"get_task_progress:1001".to_string()));
}

#[tokio::test]
async fn error_2157510677_marks_exists_and_triggers_scanner_next() {
    let dev = MockDevice::new();
    dev.push_install_rpi(Err(DeviceError::with_code(
        2157510677,
        "It seems to be installed already",
    )));
    dev.push_install_rpi(Ok(json!({"status": "success", "task_id": 2})));
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Rpi, 5000, 5), None);
    let a = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    let b = sample("b.pkg", "/games/b.pkg", "http://x/files/b.pkg");
    engine.add(a.clone()).await;
    engine.add(b.clone()).await;

    let err = engine.start(&a).await.unwrap_err();
    assert_eq!(err.code, Some(2157510677));
    wait_for(|| engine.get_state().queue[1].status == "installing").await;
    let st = engine.get_state();
    assert_eq!(st.queue[0].status, "exists");
    assert_eq!(st.queue[1].status, "installing");
    assert_eq!(st.queue[1].task, "2");
}

#[tokio::test]
async fn start_resumes_paused_task_and_pause_uses_pause_task() {
    let dev = MockDevice::new();
    dev.push_resume(Ok(json!({"status": "success"})));
    dev.push_pause(Ok(json!({"status": "success"})));
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Rpi, 5000, 5), None);
    let mut f = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    f.status = "pause".into();
    f.task = "55".into();
    engine.add(f.clone()).await;

    engine.start(&f).await.unwrap();
    assert_eq!(engine.get_state().queue[0].status, "installing");
    let calls = dev.calls();
    assert!(calls.contains(&"resume_task:55".to_string()));
    assert!(!calls.iter().any(|c| c.starts_with("install_rpi:")));

    engine.pause(&f).await.unwrap();
    assert_eq!(engine.get_state().queue[0].status, "pause");
    let calls = dev.calls();
    assert!(calls.contains(&"pause_task:55".to_string()));
    assert!(!calls.iter().any(|c| c.starts_with("stop_task:")));
}

#[tokio::test]
async fn ps5_scanner_next_sends_all_in_queue_with_delay_and_notifies() {
    let dev = MockDevice::new();
    for _ in 0..3 {
        dev.push_ps5(Ok(json!({"res": 0})));
    }
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Etahen, 5000, 8), None);
    let mut rx = engine.subscribe();
    for i in 0..3 {
        let f = sample(
            &format!("p{}.pkg", i),
            &format!("/g/p{}.pkg", i),
            &format!("http://x/files/p{}.pkg", i),
        );
        engine.add(f).await;
    }
    let t0 = Instant::now();
    engine.scanner_next().await.unwrap();
    assert!(t0.elapsed() >= Duration::from_millis(14));
    let calls = dev.calls();
    let ps5_calls: Vec<&String> = calls
        .iter()
        .filter(|c| c.starts_with("install_ps5:"))
        .collect();
    assert_eq!(ps5_calls.len(), 3);
    assert!(engine
        .get_state()
        .queue
        .iter()
        .all(|f| f.status == "Sent to PS5"));
    let mut notified = false;
    while let Ok(ev) = rx.try_recv() {
        if let QueueEvent::Notification { .. } = ev {
            notified = true;
        }
    }
    assert!(notified);
}

#[tokio::test]
async fn queue_state_persists_and_stale_installing_resets_to_in_queue() {
    let path = temp_path();
    let dev = MockDevice::new();
    dev.push_install_rpi(Ok(json!({"status": "success", "task_id": 9})));
    let engine = QueueEngine::new(
        dev.clone(),
        test_settings(TargetApp::Rpi, 5000, 5),
        Some(path.clone()),
    );
    let f = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    engine.add(f.clone()).await;
    engine.start(&f).await.unwrap();
    assert_eq!(engine.get_state().queue[0].status, "installing");
    assert!(path.exists());

    let engine2 = QueueEngine::new(
        dev.clone(),
        test_settings(TargetApp::Rpi, 5000, 5),
        Some(path.clone()),
    );
    let st = engine2.get_state();
    assert_eq!(st.queue.len(), 1);
    assert_eq!(st.queue[0].status, "in queue");
    assert_eq!(st.queue[0].task, "");
}

#[tokio::test]
async fn is_installed_find_reset_installed_and_clear_finished() {
    let dev = MockDevice::new();
    dev.push_exists(Ok(json!({"exists": "true", "size": "12345"})));
    dev.push_find(Ok(json!({"status": "success", "task_id": 42})));
    dev.push_install_rpi(Ok(json!({"status": "success", "task_id": 7})));
    dev.push_progress(Ok(json!({
        "status": "success", "transferred": 100, "length": 100,
        "rest_sec_total": 0, "preparing_percent": 100, "local_copy_percent": 100
    })));
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Rpi, 5, 5), None);
    let f = sample(
        "UP0001-CUSA10002_00-X.pkg",
        "/g/x.pkg",
        "http://x/files/x.pkg",
    );
    engine.add(f.clone()).await;

    assert_eq!(engine.is_installed(&f).await.unwrap()["exists"], "true");
    assert_eq!(engine.find(&f).await.unwrap()["task_id"], 42);
    let calls = dev.calls();
    assert!(calls.contains(&"is_exists:CUSA10001".to_string()));
    assert!(calls.contains(&"find_task:UP0001-CUSA10002_00-X.pkg".to_string()));

    engine.start(&f).await.unwrap();
    wait_for(|| {
        engine
            .get_state()
            .queue
            .iter()
            .all(|x| x.status == "finish")
    })
    .await;
    assert_eq!(engine.get_state().installed.len(), 1);
    engine.reset_installed().await;
    let st = engine.get_state();
    assert!(st.installed.is_empty());
    assert_eq!(st.queue[0].status, "finish");
    engine.clear_finished().await;
    assert!(engine.get_state().queue.is_empty());
}

#[tokio::test]
async fn goldhen_start_calls_install_goldhen_and_logs() {
    let dev = MockDevice::new();
    dev.push_goldhen(Ok(json!({"res": 0})));
    let engine = QueueEngine::new(
        dev.clone(),
        test_settings(TargetApp::Goldhen, 5000, 5),
        None,
    );
    let mut rx = engine.subscribe();
    let f = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    engine.add(f.clone()).await;
    engine.start(&f).await.unwrap();
    let calls = dev.calls();
    assert!(calls.contains(&"install_goldhen:UP0001-CUSA10001_00-TEST".to_string()));
    let mut logged = false;
    while let Ok(ev) = rx.try_recv() {
        if let QueueEvent::Ps4Log { .. } = ev {
            logged = true;
        }
    }
    assert!(logged);
}

#[tokio::test]
async fn ps5_start_returns_raw_response_for_ui_hints() {
    let dev = MockDevice::new();
    dev.push_ps5(Ok(json!({"res": -2135809020})));
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Etahen, 5000, 5), None);
    let f = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    engine.add(f.clone()).await;
    let out = engine.start(&f).await.unwrap();
    assert_eq!(
        out.and_then(|v| v.get("res").and_then(|r| r.as_i64())),
        Some(-2135809020)
    );
    assert_eq!(engine.get_state().queue[0].status, "Sent to PS5");
}

#[tokio::test]
async fn progress_failure_marks_error_and_does_not_advance_scanner() {
    let dev = MockDevice::new();
    dev.push_install_rpi(Ok(json!({"status": "success", "task_id": 77})));
    dev.push_progress(Ok(json!({"status": "fail", "error": 1})));
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Rpi, 5, 5), None);
    engine.set_scanner(true);
    let a = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    let b = sample("b.pkg", "/games/b.pkg", "http://x/files/b.pkg");
    engine.add(a.clone()).await;
    engine.add(b.clone()).await;
    engine.start(&a).await.unwrap();

    wait_for(|| engine.get_state().queue[0].status == "error").await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let st = engine.get_state();
    assert_eq!(st.queue[0].status, "error");
    assert_eq!(st.queue[0].task, "77");
    assert_eq!(st.queue[1].status, "in queue");
    let calls = dev.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.starts_with("install_rpi:"))
            .count(),
        1,
        "scanner must not advance after a failed task: {:?}",
        calls
    );
}

#[tokio::test]
async fn progress_transport_error_marks_error() {
    let dev = MockDevice::new();
    dev.push_install_rpi(Ok(json!({"status": "success", "task_id": 88})));
    dev.push_progress(Err(DeviceError::new("connection refused")));
    let engine = QueueEngine::new(dev.clone(), test_settings(TargetApp::Rpi, 5, 5), None);
    let a = sample("a.pkg", "/games/a.pkg", "http://x/files/a.pkg");
    engine.add(a.clone()).await;
    engine.start(&a).await.unwrap();

    wait_for(|| engine.get_state().queue[0].status == "error").await;
    assert_eq!(engine.get_state().queue[0].status, "error");
    assert_eq!(engine.get_state().queue[0].task, "88");
}
