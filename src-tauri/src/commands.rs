use crate::state::{AppState, ServerStatusDto};
use rps_config::AppConfig;
use rps_core::{
    create_item_from_dragged_file as core_create_item_from_dragged_file,
    create_item_from_url as core_create_item_from_url, get_item_sfo as core_get_item_sfo,
    scan_pkg_directory, PkgItem, ScanOptions,
};
use rps_goldhen::{GoldhenClient, GoldhenInstall};
use rps_net::{
    hb_store_list as fetch_hb_store, latest_release, HbStoreList, HbStoreQuery, NetworkInterface,
    ReleaseInfo,
};
use rps_ps4::RpiClient;
use rps_ps5::Ps5Client;
use rps_queue::QueueState;
use rps_server::FileServer;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};

fn err_str<E: ToString>(e: E) -> String {
    e.to_string()
}

// ---------------------------------------------------------------- config

#[tauri::command]
pub fn config_load(state: State<'_, AppState>) -> AppConfig {
    state.config_snapshot()
}

#[tauri::command]
pub fn config_save(state: State<'_, AppState>, config: AppConfig) -> Result<(), String> {
    state.apply_config(config)
}

// ------------------------------------------------------- library / items

#[tauri::command]
pub async fn scan_library(
    base_path: String,
    scan_subdir: bool,
    read_sfo: bool,
    should_prefix: bool,
) -> Vec<PkgItem> {
    scan_pkg_directory(
        &base_path,
        &ScanOptions {
            scan_subdir,
            read_sfo_header: read_sfo,
            should_prefix,
        },
    )
    .await
}

#[tauri::command]
pub async fn create_item_from_dragged_file(
    path: String,
    read_sfo: bool,
) -> Result<PkgItem, String> {
    core_create_item_from_dragged_file(&path, read_sfo).await
}

#[tauri::command]
pub fn create_item_from_url(name: String, url: String, cusa: String) -> PkgItem {
    core_create_item_from_url(&name, &url, &cusa)
}

#[tauri::command]
pub async fn expand_dropped_paths(paths: Vec<String>) -> Vec<String> {
    rps_core::expand_dropped_pkg_paths(&paths).await
}

#[tauri::command]
pub async fn get_item_sfo(path: String) -> Value {
    Value::Object(core_get_item_sfo(&path).await)
}

#[tauri::command]
pub fn list_network_interfaces() -> Vec<NetworkInterface> {
    rps_net::list_network_interfaces()
}

#[tauri::command]
pub async fn get_file_size(path: String) -> Result<u64, String> {
    tokio::fs::metadata(&path)
        .await
        .map(|m| m.len())
        .map_err(err_str)
}

#[tauri::command]
pub fn platform_info() -> Value {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let (os_type, os_release) = platform_uname();
    json!({
        "os": os,
        "arch": arch,
        "platform": os,
        "osType": os_type,
        "osRelease": os_release,
        "version": env!("CARGO_PKG_VERSION"),
        "tauri": tauri::VERSION,
    })
}

fn platform_uname() -> (String, String) {
    #[cfg(unix)]
    {
        let sys = std::process::Command::new("uname")
            .arg("-s")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let rel = std::process::Command::new("uname")
            .arg("-r")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        (sys, rel)
    }
    #[cfg(not(unix))]
    {
        (std::env::consts::OS.to_string(), String::new())
    }
}

// ---------------------------------------------------------------- server

async fn stop_server_inner(state: &AppState) -> Result<(), String> {
    let handle = state.server.lock().ok().and_then(|mut g| g.take());
    if let Some(handle) = handle {
        handle.stop().await;
    }
    Ok(())
}

async fn start_server_inner(
    state: &AppState,
    ip: String,
    port: u16,
) -> Result<ServerStatusDto, String> {
    let ip = ip.trim().to_string();
    if ip.is_empty() {
        return Err("Server IP must not be empty".into());
    }
    if port == 0 {
        return Err("Server port must be between 1 and 65535".into());
    }
    stop_server_inner(state).await?;
    let file_server = FileServer {
        table: state.routes.clone(),
        icon_cache: state.icon_cache.clone(),
    };
    match file_server.start("0.0.0.0", port).await {
        Ok(running) => {
            if let Ok(mut slot) = state.server.lock() {
                *slot = Some(running);
            }
            let dto = ServerStatusDto {
                status: "running".into(),
                ip: ip.clone(),
                port,
                error: None,
            };
            state.set_server_status(dto.clone());
            let _ = state.app.emit(
                "server-log",
                format!("Server is running at {}:{}", ip, port),
            );
            Ok(dto)
        }
        Err(e) => {
            let msg = match e {
                rps_server::ServerError::AddrInUse => format!("Port {} is already in use", port),
                other => format!("Listening error on {}:{}: {}", ip, port, other),
            };
            if let Ok(mut slot) = state.server.lock() {
                *slot = None;
            }
            let dto = ServerStatusDto {
                status: "error".into(),
                ip,
                port,
                error: Some(msg.clone()),
            };
            state.set_server_status(dto);
            let _ = state.app.emit("server-log", msg.clone());
            Err(msg)
        }
    }
}

#[tauri::command]
pub async fn server_start(
    state: State<'_, AppState>,
    ip: String,
    port: u16,
) -> Result<ServerStatusDto, String> {
    start_server_inner(&state, ip, port).await
}

#[tauri::command]
pub async fn server_stop(state: State<'_, AppState>) -> Result<ServerStatusDto, String> {
    stop_server_inner(&state).await?;
    let cfg = state.config_snapshot();
    let dto = ServerStatusDto {
        status: "stopped".into(),
        ip: cfg.server.ip,
        port: cfg.server.port,
        error: None,
    };
    state.set_server_status(dto.clone());
    let _ = state.app.emit("server-log", "Server closed");
    Ok(dto)
}

#[tauri::command]
pub async fn server_restart(
    state: State<'_, AppState>,
    ip: String,
    port: u16,
) -> Result<ServerStatusDto, String> {
    // start_server_inner validates first and stops any running server itself,
    // so an invalid request leaves an existing server untouched.
    start_server_inner(&state, ip, port).await
}

#[tauri::command]
pub fn server_status(state: State<'_, AppState>) -> ServerStatusDto {
    state
        .server_status
        .lock()
        .map(|s| s.clone())
        .unwrap_or_else(|_| ServerStatusDto::stopped())
}

#[tauri::command]
pub fn server_set_base_files(state: State<'_, AppState>, files: Vec<PkgItem>) -> Value {
    if let Ok(mut base) = state.base_files.lock() {
        *base = files;
    }
    state.refresh_file_lists()
}

#[tauri::command]
pub fn server_set_dragged_files(state: State<'_, AppState>, files: Vec<PkgItem>) -> Value {
    if let Ok(mut dragged) = state.dragged_files.lock() {
        *dragged = files;
    }
    state.refresh_file_lists()
}

#[tauri::command]
pub fn server_refresh_lists(state: State<'_, AppState>) -> Value {
    state.refresh_file_lists()
}

#[tauri::command]
pub async fn server_add_dragged_paths(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<Value, String> {
    let read_sfo = state.config_snapshot().server.read_sfo_header;
    let items = rps_core::create_items_from_dropped_paths(&paths, read_sfo).await;
    if let Ok(mut dragged) = state.dragged_files.lock() {
        merge_dragged_files(&mut dragged, items);
    }
    Ok(state.refresh_file_lists())
}

fn merge_dragged_files(dragged: &mut Vec<PkgItem>, items: Vec<PkgItem>) {
    for item in items {
        if let Some(existing) = dragged.iter_mut().find(|f| f.path == item.path) {
            *existing = item;
        } else {
            dragged.push(item);
        }
    }
}

#[tauri::command]
pub async fn check_heartbeat(state: State<'_, AppState>) -> Result<Value, String> {
    let cfg = state.config_snapshot();
    let host = if cfg.server.ip.is_empty() {
        "127.0.0.1".to_string()
    } else {
        cfg.server.ip.clone()
    };
    let url = format!("http://{}:{}/hb", host, cfg.server.port);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(2500))
        .build()
        .map_err(err_str)?;
    let resp = client.get(&url).send().await.map_err(err_str)?;
    if !resp.status().is_success() {
        return Err(format!("Heartbeat failed with status {}", resp.status()));
    }
    resp.json::<Value>().await.map_err(err_str)
}

// ----------------------------------------------------------------- queue

#[tauri::command]
pub fn queue_get_state(state: State<'_, AppState>) -> QueueState {
    state.queue.get_state()
}

#[tauri::command]
pub async fn queue_add(state: State<'_, AppState>, file: PkgItem) -> Result<(), String> {
    state.queue.add(file).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_remove(state: State<'_, AppState>, file: PkgItem) -> Result<(), String> {
    state.queue.remove(&file).await;
    Ok(())
}

#[tauri::command]
pub async fn queue_start(state: State<'_, AppState>, file: PkgItem) -> Result<Value, String> {
    state.sync_queue_settings();
    let out = state.queue.start(&file).await.map_err(|e| e.message)?;
    Ok(out.unwrap_or(Value::Null))
}

#[tauri::command]
pub async fn queue_pause(state: State<'_, AppState>, file: PkgItem) -> Result<(), String> {
    state.sync_queue_settings();
    state.queue.pause(&file).await.map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_stop(state: State<'_, AppState>, file: PkgItem) -> Result<(), String> {
    state.sync_queue_settings();
    state.queue.stop(&file).await.map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_resume(state: State<'_, AppState>, file: PkgItem) -> Result<(), String> {
    state.sync_queue_settings();
    state.queue.resume(&file).await.map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_unregister(state: State<'_, AppState>, file: PkgItem) -> Result<(), String> {
    state.sync_queue_settings();
    state.queue.unregister(&file).await.map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_is_installed(
    state: State<'_, AppState>,
    file: PkgItem,
) -> Result<Value, String> {
    state.sync_queue_settings();
    state.queue.is_installed(&file).await.map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_find(state: State<'_, AppState>, file: PkgItem) -> Result<Value, String> {
    state.sync_queue_settings();
    state.queue.find(&file).await.map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_fetch_task_info(
    state: State<'_, AppState>,
    file: PkgItem,
) -> Result<Value, String> {
    state.sync_queue_settings();
    state
        .queue
        .fetch_task_info(&file)
        .await
        .map_err(|e| e.message)
}

#[tauri::command]
pub async fn queue_reset_all(state: State<'_, AppState>) -> Result<(), String> {
    state.queue.reset_all().await;
    Ok(())
}

#[tauri::command]
pub async fn queue_reset_installed(state: State<'_, AppState>) -> Result<(), String> {
    state.queue.reset_installed().await;
    Ok(())
}

#[tauri::command]
pub async fn queue_clear_finished(state: State<'_, AppState>) -> Result<(), String> {
    state.queue.clear_finished().await;
    Ok(())
}

#[tauri::command]
pub fn queue_set_scanner(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    state.queue.set_scanner(enabled);
    Ok(())
}

#[tauri::command]
pub async fn queue_scanner_next(state: State<'_, AppState>) -> Result<(), String> {
    state.sync_queue_settings();
    state.queue.scanner_next().await.map_err(|e| e.message)
}

// --------------------------------------------------------------- devices

fn ps4_parts(state: &AppState) -> (String, u16, u64) {
    let cfg = state.config_snapshot();
    (
        cfg.ps4.ip,
        cfg.ps4.port,
        rps_ps4::effective_timeout_ms(cfg.ps4.timeout),
    )
}

#[tauri::command]
pub async fn ps4_check(state: State<'_, AppState>) -> Result<Value, String> {
    let (ip, port, timeout) = ps4_parts(&state);
    RpiClient::new(ip, port, timeout)
        .check()
        .await
        .map_err(err_str)
}

#[tauri::command]
pub async fn ps4_is_installed(state: State<'_, AppState>, cusa: String) -> Result<Value, String> {
    let (ip, port, timeout) = ps4_parts(&state);
    RpiClient::new(ip, port, timeout)
        .is_exists(&cusa)
        .await
        .map_err(err_str)
}

#[tauri::command]
pub async fn ps5_check(state: State<'_, AppState>) -> Result<(), String> {
    let (ip, port, timeout) = ps4_parts(&state);
    Ps5Client::new(ip, port, timeout)
        .check()
        .await
        .map_err(err_str)
}

#[tauri::command]
pub async fn ps5_install(state: State<'_, AppState>, url: String) -> Result<Value, String> {
    let (ip, port, timeout) = ps4_parts(&state);
    Ps5Client::new(ip, port, timeout)
        .install(&url)
        .await
        .map_err(err_str)
}

#[tauri::command]
pub async fn goldhen_check(state: State<'_, AppState>) -> Result<(), String> {
    let (ip, port, timeout) = ps4_parts(&state);
    GoldhenClient::new(ip, port, timeout)
        .check()
        .await
        .map_err(err_str)
}

#[tauri::command]
pub async fn goldhen_install(
    state: State<'_, AppState>,
    item: GoldhenInstall,
) -> Result<Value, String> {
    let (ip, port, timeout) = ps4_parts(&state);
    GoldhenClient::new(ip, port, timeout)
        .install(&item)
        .await
        .map_err(err_str)
}

// -------------------------------------------------------- external / net

#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn hb_store_list(
    state: State<'_, AppState>,
    root: Option<String>,
    page: Option<u32>,
    per_page: Option<u32>,
    search: Option<String>,
    category: Option<String>,
    order_by: Option<String>,
    is_ps5: Option<bool>,
) -> Result<HbStoreList, String> {
    let cfg = state.config_snapshot();
    let use_root = match root {
        Some(r) if !r.is_empty() => r,
        _ => {
            if cfg.use_hb_mode == "custom" {
                cfg.use_hb_custom_root.clone()
            } else {
                cfg.use_hb_root.clone()
            }
        }
    };
    let defaults = HbStoreQuery::default();
    let query = HbStoreQuery {
        page: page.unwrap_or(defaults.page),
        per_page: per_page.unwrap_or(defaults.per_page),
        search: search.unwrap_or(defaults.search),
        category: category.unwrap_or(defaults.category),
        order_by: order_by.unwrap_or(defaults.order_by),
    };
    fetch_hb_store(&use_root, &query, is_ps5.unwrap_or(false))
        .await
        .map_err(err_str)
}

#[tauri::command]
pub async fn check_latest_release() -> Result<ReleaseInfo, String> {
    latest_release().await.map_err(err_str)
}

#[tauri::command]
pub async fn tracking_config() -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(5000))
        .build()
        .map_err(err_str)?;
    let resp = client
        .get("https://rpsv2.gkiokan.net?c")
        .header("RPSV2", "7146501c4b607ecc0ec0f238e24c2a61")
        .send()
        .await
        .map_err(err_str)?;
    if !resp.status().is_success() {
        return Err(format!("tracking config status {}", resp.status()));
    }
    resp.json::<Value>().await.map_err(err_str)
}

// ---------------------------------------------------------------- shell

#[tauri::command]
pub async fn select_directory(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |path| {
        let _ = tx.send(path);
    });
    rx.await.ok().flatten().map(|p| p.to_string())
}

#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    validate_http_url(&url)?;
    app.opener().open_url(&url, None::<&str>).map_err(err_str)
}

fn validate_http_url(url: &str) -> Result<url::Url, String> {
    let parsed = url::Url::parse(url).map_err(|e| format!("invalid url: {}", e))?;
    match parsed.scheme() {
        "http" | "https" => Ok(parsed),
        other => Err(format!("unsupported url scheme: {}", other)),
    }
}

#[tauri::command]
pub async fn open_download_window(app: AppHandle, url: String) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("download") {
        let _ = existing.close();
    }
    let parsed = validate_http_url(&url)?;
    let app_for_dl = app.clone();
    tauri::WebviewWindowBuilder::new(&app, "download", tauri::WebviewUrl::External(parsed))
        .title("Download")
        .inner_size(420.0, 320.0)
        .user_agent("StoreHAX")
        .on_download(move |_webview, event| {
            match event {
                tauri::webview::DownloadEvent::Requested { url, destination } => {
                    let dir = app_for_dl
                        .path()
                        .download_dir()
                        .unwrap_or_else(|_| std::env::temp_dir());
                    std::fs::create_dir_all(&dir).ok();
                    let name = rps_net::filename_from_response(None, url.as_str());
                    *destination = dir.join(name);
                }
                tauri::webview::DownloadEvent::Finished { url, path, success } => {
                    if let Some(win) = app_for_dl.get_webview_window("download") {
                        let _ = win.close();
                    }
                    let _ = app_for_dl.emit(
                        "download-finished",
                        json!({
                            "url": url.as_str(),
                            "path": path.map(|p| p.to_string_lossy().to_string()),
                            "success": success,
                        }),
                    );
                    if success {
                        use tauri_plugin_notification::NotificationExt;
                        let _ = app_for_dl
                            .notification()
                            .builder()
                            .title("Download finished")
                            .body(url.as_str())
                            .show();
                    }
                }
                _ => {}
            }
            true
        })
        .build()
        .map(|_| ())
        .map_err(err_str)
}

#[tauri::command]
pub fn download_direct(app: AppHandle, url: String) -> Result<(), String> {
    validate_http_url(&url)?;
    tauri::async_runtime::spawn(async move {
        let dir = app
            .path()
            .download_dir()
            .or_else(|_| app.path().temp_dir())
            .unwrap_or_else(|_| std::env::temp_dir());
        match rps_net::download_file(&url, &dir, |_, _| {}).await {
            Ok(path) => {
                let _ = app.emit("download-complete", path.to_string_lossy().to_string());
            }
            Err(e) => {
                let _ = app.emit("download-error", e.to_string());
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn notify(app: AppHandle, title: String, body: String) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(err_str)
}

fn is_persistent_window(label: &str) -> bool {
    matches!(label, "main" | "server" | "info" | "ps4")
}

#[tauri::command]
pub fn window_control(
    app: AppHandle,
    action: String,
    window: Option<String>,
) -> Result<(), String> {
    let label = window.unwrap_or_else(|| "main".to_string());
    let win = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("window not found: {}", label))?;
    match action.as_str() {
        "close" => {
            if is_persistent_window(&label) {
                let _ = win.hide();
            } else {
                let _ = win.close();
            }
        }
        "minimize" => {
            let _ = win.minimize();
        }
        "maximize" => {
            if win.is_maximized().unwrap_or(false) {
                let _ = win.unmaximize();
            } else {
                let _ = win.maximize();
            }
        }
        "hide" => {
            let _ = win.hide();
        }
        "show" => {
            let _ = win.show();
            let _ = win.set_focus();
        }
        other => return Err(format!("unknown window action: {}", other)),
    }
    Ok(())
}

#[tauri::command]
pub fn show_window(app: AppHandle, label: String) -> Result<(), String> {
    let win = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("window not found: {}", label))?;
    win.show().map_err(err_str)?;
    let _ = win.set_focus();
    Ok(())
}

#[tauri::command]
pub async fn quit_app(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    stop_server_inner(&state).await?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn ps4_log(app: AppHandle, payload: Value) -> Result<(), String> {
    app.emit("ps4-log", payload).map_err(err_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_windows_hide_instead_of_closing() {
        for label in ["main", "server", "info", "ps4"] {
            assert!(is_persistent_window(label), "{}", label);
        }
        assert!(!is_persistent_window("download"));
    }

    #[test]
    fn merge_dragged_files_preserves_order_and_updates_existing() {
        let mut dragged = vec![
            PkgItem {
                name: "a".into(),
                path: "/a.pkg".into(),
                ..Default::default()
            },
            PkgItem {
                name: "b".into(),
                path: "/b.pkg".into(),
                ..Default::default()
            },
        ];
        merge_dragged_files(
            &mut dragged,
            vec![
                PkgItem {
                    name: "b2".into(),
                    path: "/b.pkg".into(),
                    ..Default::default()
                },
                PkgItem {
                    name: "c".into(),
                    path: "/c.pkg".into(),
                    ..Default::default()
                },
            ],
        );
        let paths: Vec<&str> = dragged.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, vec!["/a.pkg", "/b.pkg", "/c.pkg"]);
        assert_eq!(dragged[1].name, "b2");
        assert_eq!(dragged[2].name, "c");
    }

    #[test]
    fn validate_http_url_rejects_non_http_schemes() {
        assert!(validate_http_url("https://example.com/a").is_ok());
        assert!(validate_http_url("http://192.168.1.2:8337/hb").is_ok());
        assert!(validate_http_url("file:///etc/passwd").is_err());
        assert!(validate_http_url("javascript:alert(1)").is_err());
        assert!(validate_http_url("not a url").is_err());
    }
}
