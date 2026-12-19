use rps_ps5::{build_install_payload, Ps5Client, Ps5Error};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn spawn_server(
    chunks: Vec<Vec<u8>>,
    delay_ms: u64,
) -> (u16, Arc<Mutex<Option<Value>>>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let recorded = Arc::new(Mutex::new(None));
    let rec = recorded.clone();
    let handle = tokio::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            let mut buf = vec![0u8; 4096];
            if let Ok(Ok(n)) =
                tokio::time::timeout(Duration::from_millis(300), socket.read(&mut buf)).await
            {
                let text = String::from_utf8_lossy(&buf[..n]).to_string();
                *rec.lock().unwrap() = serde_json::from_str::<Value>(&text).ok();
            }
            if chunks.is_empty() && delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            }
            for chunk in chunks {
                let _ = socket.write_all(&chunk).await;
                let _ = socket.flush().await;
                if delay_ms > 0 {
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                }
            }
            let _ = socket.shutdown().await;
        }
    });
    (port, recorded, handle)
}

#[tokio::test]
async fn check_succeeds_when_port_accepts() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = tokio::spawn(async move {
        let _ = listener.accept().await;
    });
    let client = Ps5Client::new("127.0.0.1", port, 2000);
    client.check().await.unwrap();
    handle.abort();
}

#[tokio::test]
async fn check_fails_when_connection_refused() {
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        l.local_addr().unwrap().port()
    };
    let client = Ps5Client::new("127.0.0.1", port, 2000);
    let err = client.check().await.unwrap_err();
    assert!(matches!(err, Ps5Error::Connect { .. }));
    assert!(err.to_string().contains("connection failed"));
}

#[tokio::test]
async fn install_sends_url_json_and_parses_response() {
    let (port, recorded, handle) = spawn_server(vec![br#"{"res":0}"#.to_vec()], 0).await;
    let client = Ps5Client::new("127.0.0.1", port, 2000);
    let resp = client
        .install("http://192.168.1.2:8337/files/a.pkg")
        .await
        .unwrap();
    assert_eq!(resp["res"], 0);
    let req = recorded.lock().unwrap().clone().expect("request recorded");
    assert_eq!(req, json!({"url": "http://192.168.1.2:8337/files/a.pkg"}));
    assert_eq!(build_install_payload("x"), json!({"url": "x"}));
    handle.abort();
}

#[tokio::test]
async fn install_handles_fragmented_response() {
    let (port, _recorded, handle) =
        spawn_server(vec![br#"{"res":"#.to_vec(), b"0}".to_vec()], 20).await;
    let client = Ps5Client::new("127.0.0.1", port, 2000);
    let resp = client.install("http://x/a.pkg").await.unwrap();
    assert_eq!(resp["res"], 0);
    handle.abort();
}

#[tokio::test]
async fn install_returns_negative_res_payload() {
    let (port, _recorded, handle) = spawn_server(vec![br#"{"res":-2135809020}"#.to_vec()], 0).await;
    let client = Ps5Client::new("127.0.0.1", port, 2000);
    let resp = client.install("http://x/a.pkg").await.unwrap();
    assert_eq!(resp["res"], -2135809020i64);
    handle.abort();
}

#[tokio::test]
async fn install_times_out_when_server_does_not_respond() {
    let (port, _recorded, handle) = spawn_server(vec![], 600).await;
    let client = Ps5Client::new("127.0.0.1", port, 100);
    let err = client.install("http://x/a.pkg").await.unwrap_err();
    assert!(matches!(err, Ps5Error::Timeout { .. }), "got {:?}", err);
    assert!(err.to_string().contains("timed out"));
    handle.abort();
}
