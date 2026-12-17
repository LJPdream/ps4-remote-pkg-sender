//! axum HTTP file server, redesigned URL contract from the Rust rewrite design:
//! `GET /hb`, `GET /files/<id>`, `GET /files/<id>/icon0.png`, CORS on every response.

use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use rps_core::{ByteLruCache, PkgItem};
use rps_pkg::{read_pkg_info, ReadPkgOptions};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_util::io::ReaderStream;

const STOP_GRACE: Duration = Duration::from_millis(1000);

#[derive(Debug, Clone)]
pub struct RouteEntry {
    pub file: PkgItem,
    pub icon: bool,
}

#[derive(Debug, Default, Clone)]
pub struct RouteTable {
    map: HashMap<String, RouteEntry>,
    routes: Vec<String>,
}

impl RouteTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, file: PkgItem) -> PkgItem {
        self.add_prefixed(file, "")
    }

    pub fn add_prefixed(&mut self, mut file: PkgItem, prefix: &str) -> PkgItem {
        // Items sent back by the frontend may already carry the prefix (for
        // example `draggedServingFiles` saved via `server_set_dragged_files`).
        // Strip it first so repeated refreshes stay idempotent instead of
        // producing `/files/dragged/dragged/...`.
        let raw_id = if prefix.is_empty() {
            file.patched_filename.clone()
        } else {
            file.patched_filename
                .strip_prefix(prefix)
                .unwrap_or(&file.patched_filename)
                .to_string()
        };
        let base_id = format!("{}{}", prefix, raw_id);
        let mut id = base_id.clone();
        let mut n = 2u32;
        while self.map.contains_key(&format!("/files/{}", id)) {
            id = format!("{}-{}", base_id, n);
            n += 1;
        }
        file.patched_filename = id.clone();
        let file_route = format!("/files/{}", id);
        let icon_route = format!("/files/{}/icon0.png", id);
        self.map.insert(
            file_route.clone(),
            RouteEntry {
                file: file.clone(),
                icon: false,
            },
        );
        self.routes.push(file_route);
        self.map.insert(
            icon_route.clone(),
            RouteEntry {
                file: file.clone(),
                icon: true,
            },
        );
        self.routes.push(icon_route);
        file
    }

    pub fn resolve(&self, path: &str) -> Option<RouteEntry> {
        self.map.get(path).cloned()
    }

    pub fn list(&self, extra: &[String]) -> Vec<String> {
        let mut out = extra.to_vec();
        out.extend(self.routes.iter().cloned());
        out
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.routes.clear();
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("bind failed: {0}")]
    Bind(String),
    #[error("address already in use")]
    AddrInUse,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ServerStatus {
    Stopped,
    Running,
    Error(String),
}

struct AppState {
    table: Arc<RwLock<RouteTable>>,
    icon_cache: Arc<Mutex<ByteLruCache>>,
    local_ip: String,
    local_port: u16,
}

pub struct FileServer {
    pub table: Arc<RwLock<RouteTable>>,
    pub icon_cache: Arc<Mutex<ByteLruCache>>,
}

impl Default for FileServer {
    fn default() -> Self {
        Self::new()
    }
}

impl FileServer {
    pub fn new() -> Self {
        Self {
            table: Arc::new(RwLock::new(RouteTable::new())),
            icon_cache: Arc::new(Mutex::new(ByteLruCache::default())),
        }
    }

    pub fn set_table(&self, table: RouteTable) {
        if let Ok(mut t) = self.table.write() {
            *t = table;
        }
    }

    pub fn table(&self) -> RouteTable {
        self.table.read().map(|t| t.clone()).unwrap_or_default()
    }

    pub async fn start(self, bind_host: &str, port: u16) -> Result<RunningServer, ServerError> {
        let listener = match tokio::net::TcpListener::bind((bind_host, port)).await {
            Ok(l) => l,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                return Err(ServerError::AddrInUse)
            }
            Err(e) => return Err(ServerError::Bind(e.to_string())),
        };
        let addr = listener
            .local_addr()
            .map_err(|e| ServerError::Bind(e.to_string()))?;
        let state = Arc::new(AppState {
            table: self.table.clone(),
            icon_cache: self.icon_cache.clone(),
            local_ip: addr.ip().to_string(),
            local_port: addr.port(),
        });
        let app = Router::new().fallback(handle_request).with_state(state);
        let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
        let join = tokio::spawn(async move {
            let _ = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .await;
        });
        Ok(RunningServer {
            addr,
            table: self.table.clone(),
            shutdown: Some(shutdown_tx),
            join,
        })
    }
}

pub struct RunningServer {
    pub addr: SocketAddr,
    pub table: Arc<RwLock<RouteTable>>,
    shutdown: Option<oneshot::Sender<()>>,
    join: JoinHandle<()>,
}

impl RunningServer {
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn routes(&self) -> Vec<String> {
        self.table
            .read()
            .map(|t| t.list(&["/hb".to_string()]))
            .unwrap_or_default()
    }

    pub async fn stop(mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        // axum's graceful shutdown waits for every open connection. A PS4
        // streaming a multi-GB PKG would keep it alive forever, stalling
        // server_stop / server_restart / quit_app. Bound the wait and abort.
        let mut join = self.join;
        if tokio::time::timeout(STOP_GRACE, &mut join).await.is_err() {
            join.abort();
            let _ = join.await;
        }
    }
}

pub struct FileListsUpdate {
    pub serving_files: Vec<PkgItem>,
    pub dragged_serving_files: Vec<PkgItem>,
    pub routes: Vec<String>,
    pub table: RouteTable,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub fn update_file_lists(
    files: Vec<PkgItem>,
    dragged_files: Vec<PkgItem>,
    ip: &str,
    port: u16,
    in_queue: &HashSet<String>,
    installed: &HashSet<String>,
) -> FileListsUpdate {
    let mut table = RouteTable::new();
    let finish = |file: PkgItem, prefix: &str, table: &mut RouteTable| -> PkgItem {
        let mut updated = table.add_prefixed(file, prefix);
        let url = format!("http://{}:{}/files/{}", ip, port, updated.patched_filename);
        updated.url = Some(url.clone());
        updated.image = Some(format!("{}/icon0.png", url));
        updated.status = if installed.contains(&updated.path) {
            "installed".into()
        } else if in_queue.contains(&updated.path) {
            "in queue".into()
        } else {
            "serving".into()
        };
        updated
    };
    let serving_files: Vec<PkgItem> = files
        .into_iter()
        .map(|f| finish(f, "", &mut table))
        .collect();
    let dragged_serving_files: Vec<PkgItem> = dragged_files
        .into_iter()
        .map(|f| finish(f, "dragged/", &mut table))
        .collect();
    let routes = table.list(&["/hb".to_string()]);
    FileListsUpdate {
        serving_files,
        dragged_serving_files,
        routes,
        table,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeError;

pub fn parse_range(header: &str, total: u64) -> Result<(u64, u64), RangeError> {
    let spec = header.strip_prefix("bytes=").ok_or(RangeError)?;
    if spec.contains(',') || total == 0 {
        return Err(RangeError);
    }
    let (start_s, end_s) = spec.split_once('-').ok_or(RangeError)?;
    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().map_err(|_| RangeError)?;
        if suffix == 0 {
            return Err(RangeError);
        }
        let start = total.saturating_sub(suffix);
        Ok((start, total - 1))
    } else {
        let start: u64 = start_s.parse().map_err(|_| RangeError)?;
        if start >= total {
            return Err(RangeError);
        }
        let end = if end_s.is_empty() {
            total - 1
        } else {
            end_s.parse::<u64>().map_err(|_| RangeError)?.min(total - 1)
        };
        if end < start {
            return Err(RangeError);
        }
        Ok((start, end))
    }
}

fn cors_headers(headers: &mut HeaderMap) {
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS, PUT, PATCH, DELETE"),
    );
}

fn with_cors(mut resp: Response) -> Response {
    cors_headers(resp.headers_mut());
    resp
}

fn json_error(status: StatusCode, message: &str) -> Response {
    with_cors(
        (
            status,
            axum::Json(json!({"error": message, "time": now_ms()})),
        )
            .into_response(),
    )
}

async fn handle_request(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    req: Request,
) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let headers = req.headers().clone();

    if method == Method::OPTIONS {
        let mut resp = StatusCode::NO_CONTENT.into_response();
        resp.headers_mut().insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("Content-Type, Range"),
        );
        return with_cors(resp);
    }

    if path == "/hb" && method == Method::GET {
        let body = json!({
            "remoteAddress": peer.ip().to_string(),
            "remotePort": peer.port(),
            "localAddress": state.local_ip,
            "localPort": state.local_port,
            "message": "Congratz. Hearthbeat is working"
        });
        return with_cors(axum::Json(body).into_response());
    }

    let entry = {
        let table = match state.table.read() {
            Ok(t) => t,
            Err(_) => return json_error(StatusCode::INTERNAL_SERVER_ERROR, "route table poisoned"),
        };
        table.resolve(&path)
    };
    let Some(entry) = entry else {
        return json_error(StatusCode::NOT_FOUND, "not found");
    };
    if method != Method::GET && method != Method::HEAD {
        return json_error(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }
    if entry.icon {
        serve_icon(state, entry.file).await
    } else {
        serve_download(entry.file, &headers, method == Method::HEAD).await
    }
}

async fn serve_icon(state: Arc<AppState>, file: PkgItem) -> Response {
    let meta = match tokio::fs::metadata(&file.path).await {
        Ok(m) => m,
        Err(e) => return json_error(StatusCode::NOT_FOUND, &e.to_string()),
    };
    let mtime_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let cache_key = format!("{}|{}|{}", file.path, mtime_ms, meta.len());

    let cached = state
        .icon_cache
        .lock()
        .ok()
        .and_then(|mut c| c.get(&cache_key));
    if let Some(bytes) = cached {
        return image_response(bytes);
    }

    match read_pkg_info(
        std::path::Path::new(&file.path),
        ReadPkgOptions {
            generate_param_sfo: false,
            generate_icon0: true,
        },
    )
    .await
    {
        Ok(info) => {
            if let Some(image) = info.icon0_raw {
                if let Ok(mut c) = state.icon_cache.lock() {
                    c.set(&cache_key, image.clone());
                }
                image_response(image)
            } else {
                json_error(StatusCode::NOT_FOUND, "icon0.png not found")
            }
        }
        Err(e) => json_error(StatusCode::NOT_FOUND, &e.to_string()),
    }
}

fn image_response(bytes: Vec<u8>) -> Response {
    let mut resp = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CONTENT_LENGTH, bytes.len().to_string())
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    cors_headers(resp.headers_mut());
    resp
}

async fn serve_download(file: PkgItem, req_headers: &HeaderMap, head_only: bool) -> Response {
    let meta = match tokio::fs::metadata(&file.path).await {
        Ok(m) => m,
        Err(e) => return json_error(StatusCode::NOT_FOUND, &e.to_string()),
    };
    let total = meta.len();
    let mut file_handle = match tokio::fs::File::open(&file.path).await {
        Ok(f) => f,
        Err(e) => return json_error(StatusCode::NOT_FOUND, &e.to_string()),
    };
    let range_header = req_headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let mut status = StatusCode::OK;
    let mut start = 0u64;
    let mut length = total;
    let mut content_range: Option<String> = None;

    if let Some(range) = range_header {
        match parse_range(&range, total) {
            Ok((s, e)) => {
                start = s;
                length = e - s + 1;
                status = StatusCode::PARTIAL_CONTENT;
                content_range = Some(format!("bytes {}-{}/{}", s, e, total));
            }
            Err(_) => {
                let mut resp =
                    json_error(StatusCode::RANGE_NOT_SATISFIABLE, "range not satisfiable");
                if let Ok(v) = HeaderValue::from_str(&format!("bytes */{}", total)) {
                    resp.headers_mut().insert(header::CONTENT_RANGE, v);
                }
                return resp;
            }
        }
    }

    let disposition = content_disposition(&file.name);
    let cd_value = HeaderValue::from_str(&disposition)
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"));

    if start > 0 {
        if let Err(e) = file_handle.seek(SeekFrom::Start(start)).await {
            return json_error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
    }

    let body = if head_only {
        Body::empty()
    } else {
        let limited = file_handle.take(length);
        Body::from_stream(ReaderStream::new(limited))
    };

    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, length.to_string())
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_DISPOSITION, cd_value);
    if let Some(cr) = content_range {
        builder = builder.header(header::CONTENT_RANGE, cr);
    }
    let mut resp = builder
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    cors_headers(resp.headers_mut());
    resp
}

fn percent_encode_filename(name: &str) -> String {
    let mut out = String::new();
    for b in name.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(*b, b'-' | b'.' | b'_' | b'~') {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn content_disposition(name: &str) -> String {
    let fallback: String = name
        .chars()
        .map(|c| {
            if c.is_ascii() && !c.is_ascii_control() && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let fallback = if fallback.trim().is_empty() {
        "download.pkg".to_string()
    } else {
        fallback
    };
    format!(
        "attachment; filename=\"{}\"; filename*=UTF-8''{}",
        fallback,
        percent_encode_filename(name)
    )
}
