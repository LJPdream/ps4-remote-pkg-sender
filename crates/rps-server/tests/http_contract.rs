use rps_core::PkgItem;
use rps_fixtures::build_pkg;
use rps_server::{parse_range, update_file_lists, FileServer, RouteTable};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::AsyncWriteExt;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rps-server-{}-{}-{}",
        prefix,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_file(id: &str, path: &str, name: &str) -> PkgItem {
    PkgItem {
        name: name.into(),
        patched_filename: id.into(),
        path: path.into(),
        item_type: "local".into(),
        ..Default::default()
    }
}

#[test]
fn route_table_adds_clean_file_and_icon_paths_with_conflict_suffix() {
    let mut table = RouteTable::new();
    let first = table.add(make_file("same.pkg", "/a/same.pkg", "same.pkg"));
    assert_eq!(first.patched_filename, "same.pkg");
    let second = table.add(make_file("same.pkg", "/b/same.pkg", "same.pkg"));
    assert_ne!(second.patched_filename, "same.pkg");
    assert!(second.patched_filename.starts_with("same.pkg"));

    let dl = table.resolve("/files/same.pkg").unwrap();
    assert_eq!(dl.file.path, "/a/same.pkg");
    assert!(!dl.icon);
    let icon = table.resolve("/files/same.pkg/icon0.png").unwrap();
    assert!(icon.icon);
    assert_eq!(icon.file.path, "/a/same.pkg");
    let second_dl = table
        .resolve(&format!("/files/{}", second.patched_filename))
        .unwrap();
    assert_eq!(second_dl.file.path, "/b/same.pkg");

    // Clean contract: no case-insensitive matching, no trailing slash, no root routes.
    assert!(table.resolve("/same.pkg").is_none());
    assert!(table.resolve("/files/SAME.PKG").is_none());
    assert!(table.resolve("/files/same.pkg/").is_none());
    assert!(table.resolve("/files/same.pkg/other.png").is_none());

    assert_eq!(
        table.list(&[]),
        vec![
            "/files/same.pkg".to_string(),
            "/files/same.pkg/icon0.png".to_string(),
            format!("/files/{}", second.patched_filename),
            format!("/files/{}/icon0.png", second.patched_filename),
        ]
    );
}

#[test]
fn update_file_lists_fills_urls_statuses_and_routes() {
    let files = vec![
        make_file("UP0001-CUSA10000_00-A.pkg", "/games/a.pkg", "a.pkg"),
        make_file("b.pkg", "/games/b.pkg", "b.pkg"),
        make_file("c.pkg", "/games/c.pkg", "c.pkg"),
    ];
    let dragged = vec![make_file("d.pkg", "/tmp/d.pkg", "d.pkg")];
    let in_queue: HashSet<String> = ["/games/b.pkg".to_string()].into_iter().collect();
    let installed: HashSet<String> = ["/games/c.pkg".to_string()].into_iter().collect();

    let out = update_file_lists(files, dragged, "192.168.1.10", 8337, &in_queue, &installed);
    assert_eq!(out.serving_files.len(), 3);
    let a = &out.serving_files[0];
    assert_eq!(a.status, "serving");
    assert_eq!(
        a.url.as_deref(),
        Some("http://192.168.1.10:8337/files/UP0001-CUSA10000_00-A.pkg")
    );
    assert_eq!(
        a.image.as_deref(),
        Some("http://192.168.1.10:8337/files/UP0001-CUSA10000_00-A.pkg/icon0.png")
    );
    assert_eq!(out.serving_files[1].status, "in queue");
    assert_eq!(out.serving_files[2].status, "installed");

    let d = &out.dragged_serving_files[0];
    assert_eq!(d.patched_filename, "dragged/d.pkg");
    assert_eq!(
        d.url.as_deref(),
        Some("http://192.168.1.10:8337/files/dragged/d.pkg")
    );
    assert_eq!(
        out.routes[0], "/hb",
        "heartbeat route always first: {:?}",
        out.routes
    );
    assert!(out
        .routes
        .contains(&"/files/UP0001-CUSA10000_00-A.pkg".to_string()));
    assert!(out
        .routes
        .contains(&"/files/dragged/d.pkg/icon0.png".to_string()));
    assert!(out.table.resolve("/files/dragged/d.pkg").is_some());
}

#[test]
fn update_file_lists_does_not_double_prefix_dragged_files() {
    let files = vec![make_file("a.pkg", "/games/a.pkg", "a.pkg")];
    let dragged = vec![make_file("d.pkg", "/tmp/d.pkg", "d.pkg")];
    let first = update_file_lists(
        files.clone(),
        dragged,
        "192.168.1.10",
        8337,
        &HashSet::new(),
        &HashSet::new(),
    );

    // The frontend stores draggedServingFiles and sends them back on removal.
    let second = update_file_lists(
        files,
        first.dragged_serving_files,
        "192.168.1.10",
        8337,
        &HashSet::new(),
        &HashSet::new(),
    );

    let d = &second.dragged_serving_files[0];
    assert_eq!(d.patched_filename, "dragged/d.pkg");
    assert_eq!(
        d.url.as_deref(),
        Some("http://192.168.1.10:8337/files/dragged/d.pkg")
    );
    assert!(second.table.resolve("/files/dragged/d.pkg").is_some());
    assert!(second
        .table
        .resolve("/files/dragged/dragged/d.pkg")
        .is_none());
    assert_eq!(
        second
            .routes
            .iter()
            .filter(|r| r.as_str() == "/files/dragged/d.pkg")
            .count(),
        1
    );
}

#[test]
fn parse_range_handles_closed_open_suffix_and_invalid_ranges() {
    assert_eq!(parse_range("bytes=0-15", 100), Ok((0, 15)));
    assert_eq!(parse_range("bytes=10-", 100), Ok((10, 99)));
    assert_eq!(parse_range("bytes=-10", 100), Ok((90, 99)));
    assert_eq!(parse_range("bytes=0-999", 100), Ok((0, 99)));
    assert!(parse_range("bytes=100-200", 100).is_err());
    assert!(parse_range("bytes=20-10", 100).is_err());
    assert!(parse_range("items=0-1", 100).is_err());
    assert!(parse_range("bytes=abc", 100).is_err());
    assert!(parse_range("bytes=0-1,3-4", 100).is_err());
}

#[tokio::test]
async fn http_server_contract_hb_download_range_icon_404_cors() {
    let dir = temp_dir("http");
    let built = build_pkg(3);
    let pkg_path = dir.join("game.pkg");
    fs::write(&pkg_path, &built.buf).unwrap();
    let bad_path = dir.join("bad.pkg");
    fs::write(&bad_path, b"not a pkg").unwrap();

    let mut table = RouteTable::new();
    table.add(make_file(
        "UP0001-CUSA10003_00-TEST.pkg",
        &pkg_path.to_string_lossy(),
        "game.pkg",
    ));
    table.add(make_file(
        "nested/dir/other.pkg",
        &pkg_path.to_string_lossy(),
        "other.pkg",
    ));
    table.add(make_file("bad.pkg", &bad_path.to_string_lossy(), "bad.pkg"));

    let server = FileServer::new();
    server.set_table(table);
    let running = server.start("127.0.0.1", 0).await.unwrap();
    let base = format!("http://127.0.0.1:{}", running.local_addr().port());
    let client = reqwest::Client::new();

    // heartbeat
    let hb = client.get(format!("{base}/hb")).send().await.unwrap();
    assert_eq!(hb.status(), 200);
    assert_eq!(
        hb.headers().get("access-control-allow-origin").unwrap(),
        "*"
    );
    let hb_json: serde_json::Value = hb.json().await.unwrap();
    assert!(hb_json.get("remoteAddress").is_some());
    assert!(hb_json.get("remotePort").is_some());
    assert!(hb_json.get("localAddress").is_some());
    assert!(hb_json.get("localPort").is_some());
    assert!(hb_json["message"].as_str().unwrap().contains("Hearthbeat"));

    // download full
    let dl = client
        .get(format!("{base}/files/UP0001-CUSA10003_00-TEST.pkg"))
        .send()
        .await
        .unwrap();
    assert_eq!(dl.status(), 200);
    assert_eq!(dl.headers().get("accept-ranges").unwrap(), "bytes");
    assert_eq!(
        dl.headers()
            .get("content-length")
            .unwrap()
            .to_str()
            .unwrap(),
        built.buf.len().to_string()
    );
    let cd = dl
        .headers()
        .get("content-disposition")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        cd.contains("attachment") && cd.contains("game.pkg"),
        "cd={}",
        cd
    );
    assert!(dl.bytes().await.unwrap().as_ref() == built.buf.as_slice());

    // nested/multi-segment id
    let nested = client
        .get(format!("{base}/files/nested/dir/other.pkg"))
        .send()
        .await
        .unwrap();
    assert_eq!(nested.status(), 200);
    assert!(nested.bytes().await.unwrap().as_ref() == built.buf.as_slice());

    // Range 206
    let range = client
        .get(format!("{base}/files/UP0001-CUSA10003_00-TEST.pkg"))
        .header("Range", "bytes=0-15")
        .send()
        .await
        .unwrap();
    assert_eq!(range.status(), 206);
    assert_eq!(
        range.headers().get("content-range").unwrap(),
        &format!("bytes 0-15/{}", built.buf.len())
    );
    assert_eq!(range.headers().get("content-length").unwrap(), "16");
    let body = range.bytes().await.unwrap();
    assert!(body.as_ref() == &built.buf[..16]);

    // Range out of bounds -> 416
    let bad_range = client
        .get(format!("{base}/files/UP0001-CUSA10003_00-TEST.pkg"))
        .header("Range", "bytes=999999-")
        .send()
        .await
        .unwrap();
    assert_eq!(bad_range.status(), 416);
    assert_eq!(
        bad_range.headers().get("content-range").unwrap(),
        &format!("bytes */{}", built.buf.len())
    );

    // icon 200 + bytes
    let icon = client
        .get(format!(
            "{base}/files/UP0001-CUSA10003_00-TEST.pkg/icon0.png"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(icon.status(), 200);
    assert_eq!(icon.headers().get("content-type").unwrap(), "image/png");
    assert!(icon.bytes().await.unwrap().as_ref() == built.icon.as_slice());

    // second icon request hits cache and still returns bytes
    let icon2 = client
        .get(format!(
            "{base}/files/UP0001-CUSA10003_00-TEST.pkg/icon0.png"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(icon2.status(), 200);
    assert!(icon2.bytes().await.unwrap().as_ref() == built.icon.as_slice());

    // icon missing -> 404 JSON
    let bad_icon = client
        .get(format!("{base}/files/bad.pkg/icon0.png"))
        .send()
        .await
        .unwrap();
    assert_eq!(bad_icon.status(), 404);
    let j: serde_json::Value = bad_icon.json().await.unwrap();
    assert!(j.get("error").is_some());
    assert!(j.get("time").is_some());

    // unknown path 404 with CORS
    let missing = client
        .get(format!("{base}/does-not-exist"))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 404);
    assert_eq!(
        missing
            .headers()
            .get("access-control-allow-origin")
            .unwrap(),
        "*"
    );

    // OPTIONS preflight
    let opts = client
        .request(reqwest::Method::OPTIONS, format!("{base}/hb"))
        .send()
        .await
        .unwrap();
    assert_eq!(opts.status(), 204);
    assert_eq!(
        opts.headers().get("access-control-allow-origin").unwrap(),
        "*"
    );

    // routes list
    assert_eq!(running.routes()[0], "/hb");
    assert!(running
        .routes()
        .contains(&"/files/UP0001-CUSA10003_00-TEST.pkg/icon0.png".to_string()));

    let port = running.local_addr().port();
    running.stop().await;
    // port is released after stop
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await;
    assert!(listener.is_ok());
}

#[tokio::test]
async fn stop_times_out_and_aborts_when_a_connection_is_still_active() {
    let server = FileServer::new();
    let running = server.start("127.0.0.1", 0).await.unwrap();
    let addr = running.local_addr();
    let port = addr.port();

    // Leave a request incomplete so axum's graceful shutdown cannot finish
    // and would otherwise wait for this connection indefinitely.
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream
        .write_all(b"GET /hb HTTP/1.1\r\nHost: localhost\r\n")
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let stopped = tokio::time::timeout(std::time::Duration::from_secs(3), running.stop()).await;
    assert!(
        stopped.is_ok(),
        "stop() must not hang on active connections"
    );
    drop(stream);

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await;
    assert!(listener.is_ok(), "port must be released after forced stop");
}

#[tokio::test]
async fn non_ascii_filename_download_returns_header_and_bytes() {
    let dir = temp_dir("unicode");
    let built = build_pkg(5);
    let display_name = "游戏 CUSA12345.pkg";
    let pkg_path = dir.join(display_name);
    fs::write(&pkg_path, &built.buf).unwrap();

    let mut table = RouteTable::new();
    table.add(make_file(
        "unicode.pkg",
        &pkg_path.to_string_lossy(),
        display_name,
    ));
    let server = FileServer::new();
    server.set_table(table);
    let running = server.start("127.0.0.1", 0).await.unwrap();
    let base = format!("http://127.0.0.1:{}", running.local_addr().port());
    let resp = reqwest::Client::new()
        .get(format!("{base}/files/unicode.pkg"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.headers().get("access-control-allow-origin").unwrap(),
        "*"
    );
    let cd = resp
        .headers()
        .get("content-disposition")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(cd.contains("filename*=UTF-8''"), "cd={cd}");
    assert!(cd.contains("attachment"), "cd={cd}");
    assert!(resp.bytes().await.unwrap().as_ref() == built.buf.as_slice());
    running.stop().await;
}
