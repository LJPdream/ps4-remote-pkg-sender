use rps_config::*;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rps-config-{}-{}-{}",
        prefix,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn defaults_match_old_app_store() {
    let cfg = default_config();
    assert_eq!(cfg.lang, "en");
    assert_eq!(cfg.style, "light");
    assert_eq!(cfg.title_bar, "default");
    assert!(!cfg.use_hb);
    assert_eq!(cfg.use_hb_mode, "refactored");
    assert_eq!(cfg.use_hb_root, "http://api.pkg-zone.com/");
    assert!(cfg.serial.is_none());
    assert_eq!(cfg.server.port, 8337);
    assert!(cfg.server.auto_scan_on_startup);
    assert!(!cfg.server.scan_subdir);
    assert!(!cfg.server.read_sfo_header);
    assert_eq!(cfg.ps4.app, "rpi");
    assert_eq!(cfg.ps4.port, 12800);
    assert_eq!(cfg.ps4.port_rpi, 12800);
    assert_eq!(cfg.ps4.port_rpi_oop, 12800);
    assert_eq!(cfg.ps4.port_ftp, 2121);
    assert_eq!(cfg.ps4.port_etahen, 9090);
    assert_eq!(cfg.ps4.port_goldhen, 9090);
    assert_eq!(cfg.ps4.timeout, 2500);
    assert_eq!(cfg.ps4.update, 2200);
}

#[test]
fn missing_fields_fill_defaults_and_partial_json_loads() {
    let dir = temp_dir("partial");
    let path = dir.join("config.json");
    fs::write(
        &path,
        r#"{"lang":"zh-CN","server":{"port":9000},"ps4":{"ip":"192.168.1.50"}}"#,
    )
    .unwrap();
    let cfg = load_config(&path);
    assert_eq!(cfg.lang, "zh-CN");
    assert_eq!(cfg.server.port, 9000);
    assert!(cfg.server.auto_scan_on_startup);
    assert_eq!(cfg.server.ip, "");
    assert_eq!(cfg.ps4.ip, "192.168.1.50");
    assert_eq!(cfg.ps4.port, 12800);
    assert_eq!(cfg.style, "light");
}

#[test]
fn load_config_returns_defaults_for_missing_or_malformed_file() {
    let dir = temp_dir("bad");
    let missing = dir.join("nope.json");
    assert_eq!(load_config(&missing), default_config());
    let bad = dir.join("bad.json");
    fs::write(&bad, "{ not json").unwrap();
    assert_eq!(load_config(&bad), default_config());
}

#[test]
fn save_and_load_roundtrip_with_camel_case_json() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("nested").join("config.json");
    let mut cfg = default_config();
    cfg.lang = "zh-CN".into();
    cfg.style = "dark".into();
    cfg.title_bar = "mac".into();
    cfg.serial = Some("abc-123".into());
    cfg.server.ip = "192.168.1.10".into();
    cfg.server.port = 8444;
    cfg.server.base_path = "/games".into();
    cfg.server.read_sfo_header = true;
    cfg.ps4.app = "etaHEN".into();
    cfg.ps4.ip = "192.168.1.99".into();
    cfg.ps4.port = 9090;
    cfg.ps4.timeout = 3000;
    save_config(&path, &cfg).unwrap();

    let raw = fs::read_to_string(&path).unwrap();
    assert!(raw.contains("\"titleBar\""));
    assert!(raw.contains("\"basePath\""));
    assert!(raw.contains("\"portEtahen\""));

    let loaded = load_config(&path);
    assert_eq!(loaded, cfg);
}

#[test]
fn write_json_atomic_creates_dirs_and_replaces_content() {
    let dir = temp_dir("atomic");
    let path = dir.join("sub").join("state.json");
    write_json_atomic(&path, &serde_json::json!({"a": 1})).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap().trim(), "{\"a\":1}");
    write_json_atomic(&path, &serde_json::json!({"b": [2, 3]})).unwrap();
    let parsed: serde_json::Value = read_json(&path).unwrap();
    assert_eq!(parsed, serde_json::json!({"b": [2, 3]}));
    let leftovers: Vec<_> = fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n != "state.json")
        .collect();
    assert!(leftovers.is_empty(), "temp files left: {:?}", leftovers);
}

#[test]
fn read_json_reports_error_for_missing_file() {
    let dir = temp_dir("missing-read");
    let err = read_json::<serde_json::Value>(&dir.join("nope.json"));
    assert!(err.is_err());
}
