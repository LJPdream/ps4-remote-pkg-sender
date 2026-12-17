use axum::body::Bytes;
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Router;
use rps_ps4::{effective_timeout_ms, error_code_message, Ps4Error, RpiClient};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug)]
struct Recorded {
    path: String,
    method: String,
    content_type: String,
    body: Value,
}

#[derive(Default)]
struct MockState {
    requests: Mutex<Vec<Recorded>>,
}

async fn handler(
    State(state): State<Arc<MockState>>,
    OriginalUri(uri): OriginalUri,
    method: Method,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let text = String::from_utf8_lossy(&body).into_owned();
    let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let content_type = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    state.requests.lock().unwrap().push(Recorded {
        path: path.clone(),
        method: method.to_string(),
        content_type,
        body: parsed.clone(),
    });

    match path.as_str() {
        "/api/is_exists" => {
            if parsed.get("title_id").and_then(|v| v.as_str()) == Some("SLOW") {
                tokio::time::sleep(Duration::from_millis(400)).await;
            }
            axum::Json(json!({"status": "success", "exists": "true", "size": "12345"}))
                .into_response()
        }
        "/api/install" => {
            let url = parsed
                .get("packages")
                .and_then(|p| p.get(0))
                .and_then(|u| u.as_str())
                .unwrap_or("");
            if url.contains("fail") {
                return axum::Json(json!({"status": "fail", "error_code": 2157510677u64}))
                    .into_response();
            }
            if url.contains("unknown") {
                return axum::Json(json!({"status": "fail", "error_code": 2157510681u64}))
                    .into_response();
            }
            if url.contains("servererror") {
                return (StatusCode::INTERNAL_SERVER_ERROR, "boom").into_response();
            }
            axum::Json(json!({"status": "success", "task_id": 268435806, "title": "Tin & Kuna"}))
                .into_response()
        }
        "/api/pause_task" | "/api/stop_task" | "/api/resume_task" | "/api/unregister_task" => {
            axum::Json(json!({"status": "success"})).into_response()
        }
        "/api/get_task_progress" => {
            // JSON5 / hex response like RPI can return.
            let body = "{status: 'success', transferred: 0x1E890000, length: 0x72F620000, rest_sec_total: 0x5}";
            (StatusCode::OK, body).into_response()
        }
        "/api/find_task" => axum::Json(json!({"status": "success", "task_id": 42})).into_response(),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn spawn_mock() -> (String, u16, Arc<MockState>, tokio::task::JoinHandle<()>) {
    let state = Arc::new(MockState::default());
    let app = Router::new().fallback(handler).with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    ("127.0.0.1".to_string(), addr.port(), state, handle)
}

#[test]
fn effective_timeout_enforces_minimum_2000ms() {
    assert_eq!(effective_timeout_ms(1000), 2000);
    assert_eq!(effective_timeout_ms(2000), 2000);
    assert_eq!(effective_timeout_ms(2500), 2500);
}

#[test]
fn error_code_messages_match_old_mapping() {
    assert!(error_code_message(2157510681).contains("task doesn't exist"));
    assert!(error_code_message(2157510663).contains("already installed"));
    assert!(error_code_message(2157510677).contains("installed already"));
    assert!(error_code_message(2157510789).contains("Not enough storage"));
    assert_eq!(error_code_message(12345), "12345");
}

#[tokio::test]
async fn requests_use_rpi_contract_and_success_payloads() {
    let (host, port, state, handle) = spawn_mock().await;
    let client = RpiClient::new(host, port, 3000);

    let exists = client.is_exists("CUSA09311").await.unwrap();
    assert_eq!(exists["exists"], "true");
    assert_eq!(exists["size"], "12345");

    let installed = client
        .install("http://192.168.1.2:8337/files/a.pkg")
        .await
        .unwrap();
    assert_eq!(installed["status"], "success");
    assert_eq!(installed["task_id"], 268435806);

    client.pause_task(123).await.unwrap();
    client.stop_task(123).await.unwrap();
    client.resume_task(123).await.unwrap();
    client.unregister_task(123).await.unwrap();
    let progress = client.get_task_progress(123).await.unwrap();
    assert_eq!(progress["status"], "success");
    let found = client
        .find_task("UP0001-CUSA03041_00-REDEMPTION000002", 6)
        .await
        .unwrap();
    assert_eq!(found["task_id"], 42);

    let reqs = state.requests.lock().unwrap().clone();
    let paths: Vec<&str> = reqs.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            "/api/is_exists",
            "/api/install",
            "/api/pause_task",
            "/api/stop_task",
            "/api/resume_task",
            "/api/unregister_task",
            "/api/get_task_progress",
            "/api/find_task",
        ]
    );
    for r in &reqs {
        assert_eq!(r.method, "POST");
        assert_eq!(r.content_type, "application/x-www-form-urlencoded");
    }
    assert_eq!(reqs[0].body, json!({"title_id": "CUSA09311"}));
    assert_eq!(
        reqs[1].body,
        json!({"type": "direct", "packages": ["http://192.168.1.2:8337/files/a.pkg"]})
    );
    for r in &reqs[2..6] {
        assert_eq!(r.body, json!({"task_id": 123}));
    }
    assert_eq!(
        reqs[7].body,
        json!({"content_id": "UP0001-CUSA03041_00-REDEMPTION000002", "sub_type": 6})
    );
    handle.abort();
}

#[tokio::test]
async fn api_fail_returns_structured_error_code() {
    let (host, port, _state, handle) = spawn_mock().await;
    let client = RpiClient::new(host, port, 3000);
    let err = client.install("http://x/fail.pkg").await.unwrap_err();
    assert_eq!(err.code(), Some(2157510677));
    assert!(err.to_string().contains("installed already"));

    let err2 = client.install("http://x/unknown.pkg").await.unwrap_err();
    assert_eq!(err2.code(), Some(2157510681));
    assert!(err2.to_string().contains("task doesn't exist"));
    handle.abort();
}

#[tokio::test]
async fn json5_hex_response_is_parsed() {
    let (host, port, _state, handle) = spawn_mock().await;
    let client = RpiClient::new(host, port, 3000);
    let progress = client.get_task_progress(7).await.unwrap();
    assert_eq!(progress["status"], "success");
    // Values above u32::MAX have to survive parsing too (46 GB PKGs).
    assert_eq!(progress["transferred"].as_f64(), Some(512_294_912.0));
    assert_eq!(progress["length"].as_f64(), Some(30_859_722_752.0));
    handle.abort();
}

#[tokio::test]
async fn http_error_status_and_connection_refused_and_timeout() {
    let (host, port, _state, handle) = spawn_mock().await;
    let client = RpiClient::new(host.clone(), port, 3000);
    let err = client
        .install("http://x/servererror.pkg")
        .await
        .unwrap_err();
    assert!(matches!(err, Ps4Error::HttpStatus { status: 500, .. }));

    let refused_port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let refused = RpiClient::new("127.0.0.1", refused_port, 2000);
    let err = refused.install("http://x/a.pkg").await.unwrap_err();
    assert!(matches!(err, Ps4Error::Transport(_)));

    let fast = RpiClient::new(host, port, 50);
    let err = fast.is_exists("SLOW").await.unwrap_err();
    assert!(matches!(err, Ps4Error::Transport(_)));
    handle.abort();
}

#[tokio::test]
async fn check_uses_dummy_cusa_title() {
    let (host, port, state, handle) = spawn_mock().await;
    let client = RpiClient::new(host, port, 3000);
    client.check().await.unwrap();
    let reqs = state.requests.lock().unwrap().clone();
    assert_eq!(reqs[0].body, json!({"title_id": "CUSA000000"}));
    handle.abort();
}
