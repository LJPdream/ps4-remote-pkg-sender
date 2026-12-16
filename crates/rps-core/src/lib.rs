//! Core domain models and scanning library, ported from `src/shared/*.js`.

use futures::stream::{FuturesUnordered, StreamExt};
use rps_pkg::{read_pkg_info, PkgError, ReadPkgOptions};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

pub const SFO_KEYS: [&str; 13] = [
    "APP_TYPE",
    "APP_VER",
    "ATTRIBUTE",
    "ATTRIBUTE2",
    "CATEGORY",
    "CONTENT_ID",
    "PUBTOOLINFO",
    "PUBTOOLMINVER",
    "PUBTOOLVER",
    "SYSTEM_VER",
    "TITLE",
    "TITLE_ID",
    "VERSION",
];

pub const SFO_CONCURRENCY: usize = 8;
pub const SFO_CACHE_MAX: usize = 5000;
pub const DEFAULT_LOG_LIMIT: usize = 200;
pub const DEFAULT_PS4_LOG_LIMIT: usize = 500;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PkgItem {
    pub name: String,
    pub status: String,
    pub percentage: u32,
    pub rest: i64,
    pub task: String,
    pub ext: String,
    pub path: String,
    pub url: Option<String>,
    #[serde(rename = "type")]
    pub item_type: String,
    pub cusa: String,
    pub is_file: bool,
    pub patched_filename: String,
    pub size_in_bytes: u64,
    pub size: String,
    pub logs: Vec<Value>,
    pub sfo: Value,
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl PkgItem {
    pub fn new_empty() -> Self {
        Self {
            sfo: json!({"readSFOHeader": false}),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ScanOptions {
    pub scan_subdir: bool,
    pub read_sfo_header: bool,
    pub should_prefix: bool,
}

pub fn is_file(item: &str) -> bool {
    Path::new(item).extension().is_some()
}

pub fn is_pkg(item: &str) -> bool {
    Path::new(item)
        .extension()
        .map(|e| e.to_string_lossy().contains("pkg"))
        .unwrap_or(false)
}

/// JS `path.extname`: includes the leading dot.
pub fn extname(item: &str) -> String {
    Path::new(item)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default()
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "n/a".to_string();
    }
    let k = 1000f64;
    let sizes = ["Bytes", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];
    let i = ((bytes as f64).log(k).floor() as usize).min(sizes.len() - 1);
    let val = (bytes as f64) / k.powi(i as i32);
    let rounded = format!("{:.2}", val);
    let trimmed = rounded.trim_end_matches('0').trim_end_matches('.');
    format!("{} {}", trimmed, sizes[i])
}

pub fn extract_cusa(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut idx = 0usize;
    while idx < lower.len() {
        let Some(rel) = lower[idx..].find("cusa") else {
            break;
        };
        let pos = idx + rel;
        let start = pos + 4;
        if start + 5 <= name.len() && bytes[start..start + 5].iter().all(|b| b.is_ascii_digit()) {
            return format!("CUSA{}", &name[start..start + 5]);
        }
        idx = pos + 4;
    }
    String::new()
}

pub fn sanitize_patched_filename(name: &str, full_path: &str, should_prefix: bool) -> String {
    if should_prefix {
        let trimmed = full_path.strip_prefix('/').unwrap_or(full_path);
        trimmed
            .chars()
            .filter(|c| {
                c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.' || *c == '/'
            })
            .collect()
    } else {
        name.chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
            .collect()
    }
}

const FORBIDDEN: [&str; 8] = [
    "$RECYCLE.BIN",
    "desktop.ini",
    ".Spotlight",
    ".Spotlight-V100",
    ".Trashes",
    ".Trash",
    "Thumbs.db",
    ".DS_Store",
];

pub async fn get_files(folder: &str, deep: bool) -> Vec<String> {
    let mut files = Vec::new();
    let mut stack = vec![PathBuf::from(folder)];
    // Depth-first walk, mirroring the recursive async readdir.
    while let Some(dir) = stack.pop() {
        let mut rd = match tokio::fs::read_dir(&dir).await {
            Ok(rd) => rd,
            Err(_) => continue,
        };
        while let Ok(Some(entry)) = rd.next_entry().await {
            let name = entry.file_name().to_string_lossy().into_owned();
            if FORBIDDEN.contains(&name.as_str()) {
                continue;
            }
            let full = dir.join(&name);
            let is_dir = entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false);
            if is_dir && deep {
                stack.push(full);
            } else {
                files.push(full.to_string_lossy().into_owned());
            }
        }
    }
    files
}

struct SfoCache {
    map: HashMap<String, Map<String, Value>>,
    order: VecDeque<String>,
}

fn sfo_cache() -> &'static Mutex<SfoCache> {
    static CACHE: OnceLock<Mutex<SfoCache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Mutex::new(SfoCache {
            map: HashMap::new(),
            order: VecDeque::new(),
        })
    })
}

pub fn clear_sfo_cache() {
    if let Ok(mut c) = sfo_cache().lock() {
        c.map.clear();
        c.order.clear();
    }
}

fn metadata_cache_key(path: &str, st: &std::fs::Metadata) -> String {
    let mtime_ms = st
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{}|{}|{}", path, mtime_ms, st.len())
}

pub async fn read_sfo_cached(
    file_path: &str,
    stats: Option<&std::fs::Metadata>,
) -> Result<Map<String, Value>, String> {
    let owned_stats;
    let st: &std::fs::Metadata = match stats {
        Some(s) => s,
        None => {
            owned_stats = tokio::fs::metadata(file_path)
                .await
                .map_err(|e| e.to_string())?;
            &owned_stats
        }
    };
    let cache_key = metadata_cache_key(file_path, st);
    {
        let mut c = sfo_cache()
            .lock()
            .map_err(|_| "sfo cache poisoned".to_string())?;
        if let Some(hit) = c.map.get(&cache_key).cloned() {
            c.order.retain(|k| k != &cache_key);
            c.order.push_back(cache_key);
            return Ok(hit);
        }
    }

    let info = read_pkg_info(
        Path::new(file_path),
        ReadPkgOptions {
            generate_param_sfo: true,
            generate_icon0: false,
        },
    )
    .await
    .map_err(|e: PkgError| e.to_string())?;

    let mut sfo = Map::new();
    sfo.insert("readSFOHeader".into(), Value::Bool(true));
    if let Some(parsed) = info.param_sfo {
        for key in SFO_KEYS {
            if let Some(v) = parsed.get(key) {
                sfo.insert(key.to_string(), v.clone());
            }
        }
    }
    {
        let mut c = sfo_cache()
            .lock()
            .map_err(|_| "sfo cache poisoned".to_string())?;
        if c.map.insert(cache_key.clone(), sfo.clone()).is_none() {
            c.order.push_back(cache_key);
        }
        while c.order.len() > SFO_CACHE_MAX {
            if let Some(oldest) = c.order.pop_front() {
                c.map.remove(&oldest);
            }
        }
    }
    Ok(sfo)
}

pub async fn get_item_sfo(file_path: &str) -> Map<String, Value> {
    let mut sfo = Map::new();
    sfo.insert("readSFOHeader".into(), Value::Bool(true));
    let stats = match tokio::fs::metadata(file_path).await {
        Ok(s) => s,
        Err(_) => return sfo,
    };
    match read_sfo_cached(file_path, Some(&stats)).await {
        Ok(parsed) => {
            for key in SFO_KEYS {
                if let Some(v) = parsed.get(key) {
                    sfo.insert(key.to_string(), v.clone());
                }
            }
            sfo
        }
        Err(_) => sfo,
    }
}

fn join_full_path(folder: &str, item: &str) -> PathBuf {
    let p = Path::new(item);
    if p.is_absolute() {
        p.to_path_buf()
    } else if folder.is_empty() {
        std::env::current_dir().unwrap_or_default().join(p)
    } else {
        Path::new(folder).join(p)
    }
}

pub async fn create_item(item: &str, folder: &str, options: &ScanOptions) -> Option<PkgItem> {
    if !is_file(item) {
        return None;
    }
    let item_path = Path::new(item);
    let file_name = item_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| item.to_string());
    let full_path = join_full_path(folder, item);
    let full_path_str = full_path.to_string_lossy().into_owned();
    let patched_filename =
        sanitize_patched_filename(&file_name, &full_path_str, options.should_prefix);

    let stats = tokio::fs::metadata(&full_path).await.ok()?;
    let size_bytes = stats.len();
    let size = format_bytes(size_bytes);
    let mut cusa = extract_cusa(&file_name);
    let mut sfo_value = json!({"readSFOHeader": options.read_sfo_header});
    if options.read_sfo_header {
        match read_sfo_cached(&full_path_str, Some(&stats)).await {
            Ok(parsed) => {
                if let Some(tid) = parsed.get("TITLE_ID").and_then(|v| v.as_str()) {
                    if !tid.is_empty() {
                        cusa = tid.to_string();
                    }
                }
                sfo_value = Value::Object(parsed);
            }
            Err(_) => {
                sfo_value = json!({"readSFOHeader": true});
            }
        }
    }

    Some(PkgItem {
        name: file_name,
        status: "n/a".into(),
        percentage: 0,
        rest: 0,
        task: String::new(),
        ext: extname(item),
        path: full_path_str,
        url: None,
        item_type: "local".into(),
        cusa,
        is_file: true,
        patched_filename,
        size_in_bytes: size_bytes,
        size,
        logs: Vec::new(),
        sfo: sfo_value,
        image: None,
        data: None,
    })
}

pub async fn scan_pkg_directory(folder: &str, options: &ScanOptions) -> Vec<PkgItem> {
    if folder.is_empty() {
        return Vec::new();
    }
    let all_files = get_files(folder, options.scan_subdir).await;
    let pkg_files: Vec<String> = all_files.into_iter().filter(|f| is_pkg(f)).collect();
    let opts = *options;
    let folder_owned = folder.to_string();
    let result = map_with_concurrency(pkg_files, SFO_CONCURRENCY, move |file| {
        let folder = folder_owned.clone();
        async move { Ok::<Option<PkgItem>, String>(create_item(&file, &folder, &opts).await) }
    })
    .await
    .unwrap_or_default();
    result.into_iter().flatten().collect()
}

pub async fn create_item_from_dragged_file(path: &str, read_sfo: bool) -> Result<PkgItem, String> {
    let item_path = Path::new(path);
    let name = item_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string());
    let patched_filename = sanitize_patched_filename(&name, path, false);
    let stats = tokio::fs::metadata(path).await.map_err(|e| e.to_string())?;
    let size_bytes = stats.len();
    let mut cusa = extract_cusa(&name);
    let mut sfo_value = json!({"readSFOHeader": read_sfo});
    if read_sfo {
        if let Ok(parsed) = read_sfo_cached(path, Some(&stats)).await {
            if let Some(tid) = parsed.get("TITLE_ID").and_then(|v| v.as_str()) {
                if !tid.is_empty() {
                    cusa = tid.to_string();
                }
            }
            sfo_value = Value::Object(parsed);
        }
    }
    Ok(PkgItem {
        name,
        status: "Dragged".into(),
        percentage: 0,
        rest: 0,
        task: String::new(),
        ext: extname(path),
        path: path.to_string(),
        url: None,
        item_type: "dragged".into(),
        cusa,
        is_file: true,
        patched_filename,
        size_in_bytes: size_bytes,
        size: format_bytes(size_bytes),
        logs: Vec::new(),
        sfo: sfo_value,
        image: None,
        data: None,
    })
}

pub fn create_item_from_url(name: &str, url: &str, cusa: &str) -> PkgItem {
    let patched_filename = sanitize_patched_filename(name, name, false);
    PkgItem {
        name: name.to_string(),
        status: "url".into(),
        percentage: 0,
        rest: 0,
        task: String::new(),
        ext: "remote".into(),
        path: url.to_string(),
        url: Some(url.to_string()),
        item_type: "remote".into(),
        cusa: cusa.to_string(),
        is_file: true,
        patched_filename,
        size_in_bytes: 0,
        size: "n/a".into(),
        logs: Vec::new(),
        sfo: json!({"readSFOHeader": false}),
        image: None,
        data: None,
    }
}

pub async fn map_with_concurrency<T, R, E, F, Fut>(
    items: Vec<T>,
    limit: usize,
    mut worker: F,
) -> Result<Vec<R>, E>
where
    F: FnMut(T) -> Fut,
    Fut: std::future::Future<Output = Result<R, E>>,
{
    let len = items.len();
    if len == 0 {
        return Ok(Vec::new());
    }
    let max = limit.max(1).min(len);
    let mut iter = items.into_iter();
    let mut results: Vec<Option<R>> = (0..len).map(|_| None).collect();
    let mut active = FuturesUnordered::new();
    let mut next_idx = 0usize;
    let mut make_fut = |idx: usize, item: T| {
        let fut = worker(item);
        async move { (idx, fut.await) }
    };
    for _ in 0..max {
        if let Some(item) = iter.next() {
            let idx = next_idx;
            next_idx += 1;
            active.push(make_fut(idx, item));
        }
    }
    while let Some((idx, res)) = active.next().await {
        match res {
            Ok(v) => results[idx] = Some(v),
            Err(e) => return Err(e),
        }
        if next_idx < len {
            if let Some(item) = iter.next() {
                let idx = next_idx;
                next_idx += 1;
                active.push(make_fut(idx, item));
            }
        }
    }
    Ok(results.into_iter().map(|r| r.unwrap()).collect())
}

pub struct ByteLruCache {
    pub max_entries: usize,
    pub max_bytes: usize,
    map: HashMap<String, Vec<u8>>,
    order: VecDeque<String>,
    bytes: usize,
}

impl Default for ByteLruCache {
    fn default() -> Self {
        Self::new(200, 32 * 1024 * 1024)
    }
}

impl ByteLruCache {
    pub fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            max_entries,
            max_bytes,
            map: HashMap::new(),
            order: VecDeque::new(),
            bytes: 0,
        }
    }
    pub fn get(&mut self, key: &str) -> Option<Vec<u8>> {
        let value = self.map.get(key).cloned()?;
        self.order.retain(|k| k != key);
        self.order.push_back(key.to_string());
        Some(value)
    }
    pub fn set(&mut self, key: &str, value: Vec<u8>) {
        if self.map.contains_key(key) {
            if let Some(old) = self.map.remove(key) {
                self.bytes = self.bytes.saturating_sub(old.len());
            }
            self.order.retain(|k| k != key);
        }
        if value.len() > self.max_bytes {
            return;
        }
        self.bytes += value.len();
        self.map.insert(key.to_string(), value);
        self.order.push_back(key.to_string());
        while self.map.len() > self.max_entries || self.bytes > self.max_bytes {
            let Some(oldest_key) = self.order.pop_front() else {
                break;
            };
            if let Some(old) = self.map.remove(&oldest_key) {
                self.bytes = self.bytes.saturating_sub(old.len());
            }
        }
    }
    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
        self.bytes = 0;
    }
    pub fn size(&self) -> usize {
        self.map.len()
    }
    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

pub fn push_capped<T>(list: &mut Vec<T>, item: T, limit: usize) {
    list.insert(0, item);
    if limit > 0 && list.len() > limit {
        list.truncate(limit);
    }
}

/// Expand dropped paths to `.pkg` files: directories are scanned recursively
/// and non-PKG files are ignored (matches the old DefaultLayout drop behavior).
pub async fn expand_dropped_pkg_paths(paths: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for path in paths {
        let meta = match tokio::fs::metadata(path).await {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            for f in get_files(path, true).await {
                if is_pkg(&f) && seen.insert(f.clone()) {
                    out.push(f);
                }
            }
        } else if is_pkg(path) && seen.insert(path.clone()) {
            out.push(path.clone());
        }
    }
    out
}

pub async fn create_items_from_dropped_paths(paths: &[String], read_sfo: bool) -> Vec<PkgItem> {
    let mut items = Vec::new();
    for f in expand_dropped_pkg_paths(paths).await {
        if let Ok(item) = create_item_from_dragged_file(&f, read_sfo).await {
            items.push(item);
        }
    }
    items
}
