//! HB Store, GitHub release check, direct downloader and IPv4 interface
//! enumeration (spec §HB Store、更新检查、遥测与下载 / §前端桥接).

use futures_util::StreamExt;
use reqwest::header::{CONTENT_DISPOSITION, USER_AGENT};
use rps_core::{format_bytes, sanitize_patched_filename, PkgItem};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::io::AsyncWriteExt;

pub const STOREHAX_UA: &str = "StoreHAX";
pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/gkiokan/ps4-remote-pkg-sender/releases/latest";

#[derive(Debug, Error)]
pub enum NetError {
    #[error("network error: {0}")]
    Transport(String),
    #[error("challenge required: {0}")]
    Challenge(String),
    #[error("http error {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("parse error: {0}")]
    Parse(String),
    #[error("io error: {0}")]
    Io(String),
}

#[derive(Debug, Clone)]
pub struct HbStoreQuery {
    pub page: u32,
    pub per_page: u32,
    pub search: String,
    pub category: String,
    pub order_by: String,
}

impl Default for HbStoreQuery {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 15,
            search: String::new(),
            category: "all".into(),
            order_by: "created_at".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HbStoreList {
    pub items: Vec<PkgItem>,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseInfo {
    pub tag: String,
    pub version: Option<String>,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub title: String,
    pub ip: String,
}

fn to_http(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("https://") {
        format!("http://{}", rest)
    } else {
        url.to_string()
    }
}

pub fn hb_item_to_pkg(item: &Value, _root: &str, is_ps5: bool) -> Option<PkgItem> {
    let name = item.get("name").and_then(|v| v.as_str())?;
    let file = item.get("file").and_then(|v| v.as_str()).unwrap_or("");
    let file_ps5 = item.get("file_ps5").and_then(|v| v.as_str()).unwrap_or("");
    let mut file_path = if !file.is_empty() {
        to_http(file)
    } else if !file_ps5.is_empty() {
        to_http(file_ps5)
    } else {
        String::new()
    };
    if is_ps5 && !file_ps5.is_empty() {
        file_path = to_http(file_ps5);
    }
    let size_bytes = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
    let patched_filename = sanitize_patched_filename(name, name, false);
    let url = if file_path.is_empty() {
        None
    } else {
        Some(file_path.clone())
    };
    Some(PkgItem {
        name: name.to_string(),
        status: "remote".into(),
        percentage: 0,
        rest: 0,
        task: String::new(),
        ext: "pkg".into(),
        path: file_path,
        url,
        item_type: item
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("remote")
            .to_string(),
        cusa: item
            .get("cusa")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        is_file: true,
        patched_filename,
        size_in_bytes: size_bytes,
        size: format_bytes(size_bytes),
        logs: Vec::new(),
        sfo: json!({"readSFOHeader": false}),
        image: None,
        data: Some(item.clone()),
    })
}

fn is_challenge_response(status: u16, content_type: &str, body: &str) -> bool {
    if status == 403 || status == 429 || status == 503 {
        return true;
    }
    let is_html = content_type.to_ascii_lowercase().contains("text/html");
    is_html
        && (body.contains("Just a moment")
            || body.contains("cf-chl")
            || body.contains("challenge-platform")
            || body.contains("Attention Required"))
}

pub async fn hb_store_list(
    root: &str,
    query: &HbStoreQuery,
    is_ps5: bool,
) -> Result<HbStoreList, NetError> {
    let client = reqwest::Client::builder()
        .user_agent(STOREHAX_UA)
        .cookie_store(true)
        .build()
        .map_err(|e| NetError::Transport(e.to_string()))?;
    let base = if root.ends_with('/') {
        root.to_string()
    } else {
        format!("{}/", root)
    };
    let url = format!("{}pkg/all", base);
    let resp = client
        .get(&url)
        .query(&[
            ("per_page", query.per_page.to_string()),
            ("page", query.page.to_string()),
            ("search", query.search.clone()),
            ("category", query.category.clone()),
            ("orderBy", query.order_by.clone()),
        ])
        .send()
        .await
        .map_err(|e| NetError::Transport(e.to_string()))?;
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let text = resp
        .text()
        .await
        .map_err(|e| NetError::Transport(e.to_string()))?;

    if is_challenge_response(status, &content_type, &text) {
        let preview: String = text.chars().take(120).collect();
        return Err(NetError::Challenge(preview));
    }
    if !(200..300).contains(&status) {
        return Err(NetError::HttpStatus {
            status,
            body: text.chars().take(300).collect(),
        });
    }
    let value: Value = serde_json::from_str(&text).map_err(|e| NetError::Parse(e.to_string()))?;
    let items_object = value.get("items");
    let raw_items = items_object
        .and_then(|i| i.get("data"))
        .and_then(|d| d.as_array())
        .or_else(|| value.get("data").and_then(|d| d.as_array()))
        .cloned()
        .unwrap_or_default();
    let parse_total = |v: &Value| {
        v.as_u64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
    };
    let total = items_object
        .and_then(|i| i.get("total"))
        .and_then(parse_total)
        .or_else(|| value.get("total").and_then(parse_total))
        .unwrap_or(raw_items.len() as u64);
    let items = raw_items
        .iter()
        .filter_map(|item| hb_item_to_pkg(item, root, is_ps5))
        .collect();
    Ok(HbStoreList { items, total })
}

pub fn compare_versions(v1: &str, v2: &str) -> i32 {
    let p1: Vec<i64> = v1
        .split('.')
        .map(|s| s.parse::<i64>().unwrap_or(0))
        .collect();
    let p2: Vec<i64> = v2
        .split('.')
        .map(|s| s.parse::<i64>().unwrap_or(0))
        .collect();
    let len = p1.len().max(p2.len());
    for i in 0..len {
        let a = p1.get(i).copied().unwrap_or(0);
        let b = p2.get(i).copied().unwrap_or(0);
        if a < b {
            return -1;
        }
        if a > b {
            return 1;
        }
    }
    0
}

pub async fn fetch_latest_release(url: &str) -> Result<ReleaseInfo, NetError> {
    let client = reqwest::Client::builder()
        .user_agent("PS4RemotePKGSender")
        .build()
        .map_err(|e| NetError::Transport(e.to_string()))?;
    let resp = client
        .get(url)
        .header(USER_AGENT, "PS4RemotePKGSender")
        .send()
        .await
        .map_err(|e| NetError::Transport(e.to_string()))?;
    let status = resp.status().as_u16();
    let text = resp
        .text()
        .await
        .map_err(|e| NetError::Transport(e.to_string()))?;
    if !(200..300).contains(&status) {
        return Err(NetError::HttpStatus {
            status,
            body: text.chars().take(300).collect(),
        });
    }
    let value: Value = serde_json::from_str(&text).map_err(|e| NetError::Parse(e.to_string()))?;
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let version = if tag.is_empty() {
        None
    } else {
        Some(tag.trim_start_matches('v').to_string())
    };
    let html_url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let assets = value
        .get("assets")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    Some(ReleaseAsset {
                        name: a.get("name")?.as_str()?.to_string(),
                        url: a.get("browser_download_url")?.as_str()?.to_string(),
                        size: a.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(ReleaseInfo {
        tag,
        version,
        html_url,
        assets,
    })
}

pub async fn latest_release() -> Result<ReleaseInfo, NetError> {
    fetch_latest_release(GITHUB_LATEST_RELEASE_URL).await
}

fn sanitize_filename(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name).trim();
    // Windows rejects these characters plus trailing dots/spaces, and treats
    // reserved device names (CON, NUL, COM1, ...) as non-creatable files.
    let mut cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    while cleaned.ends_with('.') || cleaned.ends_with(' ') {
        cleaned.pop();
    }
    let cleaned = cleaned.trim();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "download".into();
    }
    let stem = cleaned
        .split('.')
        .next()
        .unwrap_or(cleaned)
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && (b'1'..=b'9').contains(&stem.as_bytes()[3]));
    if reserved {
        format!("_{}", cleaned)
    } else {
        cleaned.to_string()
    }
}

pub fn filename_from_response(content_disposition: Option<&str>, url: &str) -> String {
    if let Some(cd) = content_disposition {
        let lower = cd.to_ascii_lowercase();
        if let Some(pos) = lower.find("filename=") {
            let rest = &cd[pos + "filename=".len()..];
            let raw = if let Some(stripped) = rest.strip_prefix('"') {
                stripped.split('"').next().unwrap_or("")
            } else {
                rest.split(';').next().unwrap_or("").trim()
            };
            if !raw.is_empty() {
                return sanitize_filename(raw);
            }
        }
    }
    if let Ok(parsed) = reqwest::Url::parse(url) {
        if let Some(mut segments) = parsed.path_segments() {
            if let Some(last) = segments.next_back() {
                if !last.is_empty() {
                    return sanitize_filename(last);
                }
            }
        }
    }
    "download".into()
}

pub async fn download_file<F: FnMut(u64, Option<u64>)>(
    url: &str,
    dest_dir: &Path,
    mut progress: F,
) -> Result<PathBuf, NetError> {
    let client = reqwest::Client::builder()
        .user_agent(STOREHAX_UA)
        .build()
        .map_err(|e| NetError::Transport(e.to_string()))?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| NetError::Transport(e.to_string()))?;
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        let body = resp.text().await.unwrap_or_default();
        return Err(NetError::HttpStatus {
            status,
            body: body.chars().take(300).collect(),
        });
    }
    let content_disposition = resp
        .headers()
        .get(CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let total = resp.content_length();
    let filename = filename_from_response(content_disposition.as_deref(), url);
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| NetError::Io(e.to_string()))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp_path = dest_dir.join(format!(
        ".{}.part-{}-{}",
        filename,
        std::process::id(),
        stamp
    ));
    let final_path = dest_dir.join(&filename);

    let result: Result<(), NetError> = async {
        let mut file = tokio::fs::File::create(&temp_path)
            .await
            .map_err(|e| NetError::Io(e.to_string()))?;
        let mut downloaded = 0u64;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| NetError::Transport(e.to_string()))?;
            file.write_all(&chunk)
                .await
                .map_err(|e| NetError::Io(e.to_string()))?;
            downloaded += chunk.len() as u64;
            progress(downloaded, total);
        }
        file.flush()
            .await
            .map_err(|e| NetError::Io(e.to_string()))?;
        drop(file);
        tokio::fs::rename(&temp_path, &final_path)
            .await
            .map_err(|e| NetError::Io(e.to_string()))?;
        Ok(())
    }
    .await;

    if let Err(e) = result {
        let _ = tokio::fs::remove_file(&temp_path).await;
        return Err(e);
    }
    Ok(final_path)
}

pub fn list_network_interfaces() -> Vec<NetworkInterface> {
    let mut ifaces = Vec::new();
    let mut counts: HashMap<String, u32> = HashMap::new();
    if let Ok(list) = if_addrs::get_if_addrs() {
        for iface in list {
            if let if_addrs::IfAddr::V4(v4) = &iface.addr {
                if v4.ip.is_loopback() {
                    continue;
                }
                let alias = counts.entry(iface.name.clone()).or_insert(0);
                let title = if *alias >= 1 {
                    format!("{}-{}:{}", iface.name, *alias, v4.ip)
                } else {
                    format!("{}: {}", iface.name, v4.ip)
                };
                *alias += 1;
                ifaces.push(NetworkInterface {
                    title,
                    ip: v4.ip.to_string(),
                });
            }
        }
    }
    ifaces
}
