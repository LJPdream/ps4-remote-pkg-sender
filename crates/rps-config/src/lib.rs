//! Typed configuration schema and atomic JSON persistence.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub lang: String,
    pub style: String,
    pub title_bar: String,
    pub use_hb: bool,
    pub use_hb_mode: String,
    pub use_hb_root: String,
    pub use_hb_custom_root: String,
    pub show_config_object: bool,
    pub enable_external_links: bool,
    pub enable_system_notifications: bool,
    pub serial: Option<String>,
    pub server: ServerConfig,
    pub ps4: Ps4Config,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerConfig {
    pub ip: String,
    pub port: u16,
    pub base_path: String,
    pub auto_scan_on_startup: bool,
    pub scan_subdir: bool,
    pub prepend_full_path: bool,
    pub enable_queue_scanner: bool,
    pub read_sfo_header: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Ps4Config {
    pub ip: String,
    pub app: String,
    pub name: String,
    pub port: u16,
    pub port_rpi: u16,
    pub port_rpi_oop: u16,
    pub port_ftp: u16,
    pub port_etahen: u16,
    pub port_goldhen: u16,
    pub timeout: u64,
    pub update: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: "en".into(),
            style: "light".into(),
            title_bar: "default".into(),
            use_hb: false,
            use_hb_mode: "refactored".into(),
            use_hb_root: "http://api.pkg-zone.com/".into(),
            use_hb_custom_root: String::new(),
            show_config_object: false,
            enable_external_links: false,
            enable_system_notifications: false,
            serial: None,
            server: ServerConfig::default(),
            ps4: Ps4Config::default(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            ip: String::new(),
            port: 8337,
            base_path: String::new(),
            auto_scan_on_startup: true,
            scan_subdir: false,
            prepend_full_path: false,
            enable_queue_scanner: false,
            read_sfo_header: false,
        }
    }
}

impl Default for Ps4Config {
    fn default() -> Self {
        Self {
            ip: String::new(),
            app: "rpi".into(),
            name: String::new(),
            port: 12800,
            port_rpi: 12800,
            port_rpi_oop: 12800,
            port_ftp: 2121,
            port_etahen: 9090,
            port_goldhen: 9090,
            timeout: 2500,
            update: 2200,
        }
    }
}

pub fn default_config() -> AppConfig {
    AppConfig::default()
}

pub fn load_config(path: &Path) -> AppConfig {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<AppConfig>(&raw).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(path: &Path, cfg: &AppConfig) -> std::io::Result<()> {
    write_json_atomic(path, cfg)
}

pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let data = serde_json::to_string(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "state.json".into());
    let tmp_path = path.with_file_name(format!(
        ".{}.tmp-{}-{}",
        file_name,
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    if let Err(e) = fs::write(&tmp_path, data) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }
    Ok(())
}

pub fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}
