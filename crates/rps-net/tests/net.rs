use axum::body::Body;
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use rps_net::*;
use serde_json::json;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MockState {
    requests: Mutex<Vec<(String, String)>>,
}

async fn handler(
    State(state): State<Arc<MockState>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
) -> Response {
    let path = uri.path().to_string();
    let query = uri.query().unwrap_or("").to_string();
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    state
        .requests
        .lock()
        .unwrap()
        .push((format!("{}?{}", path, query), ua));

    if path.starts_with("/challenge") {
        return Response::builder()
            .status(StatusCode::FORBIDDEN)
            .header("content-type", "text/html")
            .body(Body::from(
                "<html><title>Just a moment...</title><body>cf-chl</body></html>",
            ))
            .unwrap();
    }
    if path == "/challenge200/pkg/all" {
        return Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "text/html")
            .body(Body::from("<html>Just a moment...</html>"))
            .unwrap();
    }
    if path == "/broken/pkg/all" {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .header("content-type", "text/plain")
            .body(Body::from("server exploded"))
            .unwrap();
    }
    match path.as_str() {
        "/pkg/all" => axum::Json(json!({
            "items": {
                "data": [
                    {
                        "name": "Game One!.pkg",
                        "file": "https://cdn.example.com/files/a.pkg",
                        "file_ps5": "https://cdn.example.com/files/a_ps5.pkg",
                        "size": 1500000,
                        "type": "game",
                        "cusa": "CUSA12345"
                    },
                    {
                        "name": "NoFile",
                        "size": 0,
                        "type": "utility",
                        "cusa": "CUSA00000"
                    }
                ],
                "current_page": 1,
                "last_page": 1,
                "total": 2
            }
        }))
        .into_response(),
        "/releases/latest" => axum::Json(json!({
            "tag_name": "v3.1.0",
            "html_url": "https://github.com/gkiokan/ps4-remote-pkg-sender/releases/tag/v3.1.0",
            "assets": [
                {"name": "app.dmg", "browser_download_url": "https://dl.example.com/app.dmg", "size": 123456}
            ]
        }))
        .into_response(),
        "/download/game.pkg" => Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "application/octet-stream")
            .header("content-length", "100000")
            .header(
                "content-disposition",
                "attachment; filename=\"Game One.pkg\"",
            )
            .body(Body::from(vec![0x5au8; 100_000]))
            .unwrap(),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn spawn_mock() -> (String, Arc<MockState>, tokio::task::JoinHandle<()>) {
    let state = Arc::new(MockState::default());
    let app = Router::new().fallback(handler).with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://127.0.0.1:{}", addr.port()), state, handle)
}

#[tokio::test]
async fn hb_store_list_sends_query_and_storehax_ua_and_maps_items() {
    let (base, state, handle) = spawn_mock().await;
    let query = HbStoreQuery {
        page: 2,
        per_page: 15,
        search: "game".into(),
        category: "all".into(),
        order_by: "created_at".into(),
    };
    let ps4_list = hb_store_list(&format!("{}/", base), &query, false)
        .await
        .unwrap();
    assert_eq!(ps4_list.total, 2);
    let ps4_items = ps4_list.items;
    assert_eq!(ps4_items.len(), 2);
    let first = &ps4_items[0];
    assert_eq!(first.name, "Game One!.pkg");
    assert_eq!(first.status, "remote");
    assert_eq!(first.item_type, "game");
    assert_eq!(first.ext, "pkg");
    assert_eq!(first.patched_filename, "GameOne.pkg");
    assert_eq!(
        first.url.as_deref(),
        Some("http://cdn.example.com/files/a.pkg")
    );
    assert_eq!(first.path, "http://cdn.example.com/files/a.pkg");
    assert_eq!(first.size_in_bytes, 1_500_000);
    assert_eq!(first.size, "1.5 MB");
    assert_eq!(first.cusa, "CUSA12345");
    assert_eq!(first.data.as_ref().unwrap()["name"], "Game One!.pkg");
    let second = &ps4_items[1];
    assert_eq!(second.size, "n/a");
    assert!(second.url.is_none());

    let ps5_list = hb_store_list(&format!("{}/", base), &query, true)
        .await
        .unwrap();
    let ps5_items = ps5_list.items;
    assert_eq!(
        ps5_items[0].url.as_deref(),
        Some("http://cdn.example.com/files/a_ps5.pkg")
    );

    let reqs = state.requests.lock().unwrap().clone();
    assert_eq!(reqs[0].1, "StoreHAX");
    let (url, _) = &reqs[0];
    assert!(url.starts_with("/pkg/all?"));
    assert!(url.contains("per_page=15"), "{}", url);
    assert!(url.contains("page=2"));
    assert!(url.contains("search=game"));
    assert!(url.contains("category=all"));
    assert!(url.contains("orderBy=created_at"));
    handle.abort();
}

#[tokio::test]
async fn hb_store_challenge_and_http_errors_are_structured() {
    let (base, _state, handle) = spawn_mock().await;
    let q = HbStoreQuery::default();
    let err = hb_store_list(&format!("{}/challenge/", base), &q, false)
        .await
        .unwrap_err();
    assert!(matches!(err, NetError::Challenge(_)), "got {:?}", err);

    let err200 = hb_store_list(&format!("{}/challenge200/", base), &q, false)
        .await
        .unwrap_err();
    assert!(matches!(err200, NetError::Challenge(_)), "got {:?}", err200);

    let err500 = hb_store_list(&format!("{}/broken/", base), &q, false)
        .await
        .unwrap_err();
    assert!(
        matches!(err500, NetError::HttpStatus { status: 500, .. }),
        "got {:?}",
        err500
    );
    handle.abort();
}

#[tokio::test]
async fn latest_release_and_version_compare() {
    let (base, _state, handle) = spawn_mock().await;
    let release = fetch_latest_release(&format!("{}/releases/latest", base))
        .await
        .unwrap();
    assert_eq!(release.tag, "v3.1.0");
    assert_eq!(release.version.as_deref(), Some("3.1.0"));
    assert_eq!(release.assets.len(), 1);
    assert_eq!(release.assets[0].name, "app.dmg");
    assert_eq!(release.assets[0].url, "https://dl.example.com/app.dmg");
    assert_eq!(release.assets[0].size, 123456);
    assert!(release.html_url.contains("releases/tag/v3.1.0"));

    assert_eq!(compare_versions("2.10.5", "3.0.0"), -1);
    assert_eq!(compare_versions("3.0.0", "3.0.0"), 0);
    assert_eq!(compare_versions("3.1.0", "3.0.0"), 1);
    assert_eq!(compare_versions("3.0", "3.0.0"), 0);
    handle.abort();
}

#[tokio::test]
async fn download_file_streams_bytes_reports_progress_and_uses_filename() {
    let (base, _state, handle) = spawn_mock().await;
    let dir = std::env::temp_dir().join(format!(
        "rps-net-dl-{}-{}",
        std::process::id(),
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let mut events: Vec<(u64, Option<u64>)> = Vec::new();
    let path = download_file(
        &format!("{}/download/game.pkg", base),
        &dir,
        |done, total| {
            events.push((done, total));
        },
    )
    .await
    .unwrap();
    assert_eq!(path.file_name().unwrap().to_string_lossy(), "Game One.pkg");
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(bytes.len(), 100_000);
    assert!(bytes.iter().all(|b| *b == 0x5a));
    assert!(!events.is_empty());
    assert_eq!(events.last().copied(), Some((100_000, Some(100_000))));
    handle.abort();
}

#[test]
fn filename_derivation_handles_headers_urls_and_traversal() {
    assert_eq!(
        filename_from_response(Some("attachment; filename=\"a b.pkg\""), "http://x/y.pkg"),
        "a b.pkg"
    );
    assert_eq!(
        filename_from_response(Some("attachment; filename=plain.pkg"), "http://x/y.pkg"),
        "plain.pkg"
    );
    assert_eq!(
        filename_from_response(
            Some("attachment; filename=\"../../evil.pkg\""),
            "http://x/y.pkg"
        ),
        "evil.pkg"
    );
    assert_eq!(
        filename_from_response(None, "http://x/files/foo.pkg?token=1"),
        "foo.pkg"
    );
    assert_eq!(filename_from_response(None, "http://x/"), "download");
    // Windows-illegal characters, trailing dots/spaces and reserved names.
    assert_eq!(
        filename_from_response(
            Some("attachment; filename=\"a:b?c*.pkg\""),
            "http://x/y.pkg"
        ),
        "a_b_c_.pkg"
    );
    assert_eq!(
        filename_from_response(
            Some("attachment; filename=\"trailing. \""),
            "http://x/y.pkg"
        ),
        "trailing"
    );
    assert_eq!(
        filename_from_response(Some("attachment; filename=\"CON.pkg\""), "http://x/y.pkg"),
        "_CON.pkg"
    );
    assert_eq!(
        filename_from_response(Some("attachment; filename=\"lpt1\""), "http://x/y.pkg"),
        "_lpt1"
    );
    assert_eq!(
        filename_from_response(Some("attachment; filename=\"COM10.pkg\""), "http://x/y.pkg"),
        "COM10.pkg"
    );
}

#[test]
fn list_network_interfaces_returns_ipv4_entries() {
    let ifaces = list_network_interfaces();
    for iface in &ifaces {
        assert!(!iface.title.is_empty());
        assert!(
            iface.ip.parse::<std::net::Ipv4Addr>().is_ok(),
            "ip={}",
            iface.ip
        );
    }
}
