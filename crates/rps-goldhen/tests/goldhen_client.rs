use rps_goldhen::{GoldhenClient, GoldhenError, GoldhenInstall};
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

fn sample_install() -> GoldhenInstall {
    GoldhenInstall {
        id: "UP0001-CUSA16261_00-TEST00000000001".into(),
        content_url: "http://192.168.1.2:8337/files/a.pkg".into(),
        icon_path: "http://192.168.1.2:8337/files/a.pkg/icon0.png".into(),
        content_name: "Blasphemous".into(),
    }
}

#[tokio::test]
async fn check_succeeds_when_port_accepts() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = tokio::spawn(async move {
        let _ = listener.accept().await;
    });
    let client = GoldhenClient::new("127.0.0.1", port, 2000);
    client.check().await.unwrap();
    handle.abort();
}

#[tokio::test]
async fn check_fails_when_connection_refused() {
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        l.local_addr().unwrap().port()
    };
    let client = GoldhenClient::new("127.0.0.1", port, 2000);
    let err = client.check().await.unwrap_err();
    assert!(matches!(err, GoldhenError::Connect { .. }));
}

#[tokio::test]
async fn install_sends_goldhen_payload_and_parses_response() {
    let (port, recorded, handle) = spawn_server(vec![br#"{"res":0}"#.to_vec()], 0).await;
    let client = GoldhenClient::new("127.0.0.1", port, 2000);
    let resp = client.install(&sample_install()).await.unwrap();
    assert_eq!(resp["res"], 0);
    let req = recorded.lock().unwrap().clone().expect("request");
    assert_eq!(
        req,
        json!({
            "id": "UP0001-CUSA16261_00-TEST00000000001",
            "contentUrl": "http://192.168.1.2:8337/files/a.pkg",
            "iconPath": "http://192.168.1.2:8337/files/a.pkg/icon0.png",
            "contentName": "Blasphemous"
        })
    );
    handle.abort();
}

#[tokio::test]
async fn install_handles_fragmented_response_and_timeout() {
    let (port, _rec, handle) = spawn_server(vec![br#"{"res":"#.to_vec(), b"0}".to_vec()], 15).await;
    let client = GoldhenClient::new("127.0.0.1", port, 2000);
    assert_eq!(client.install(&sample_install()).await.unwrap()["res"], 0);
    handle.abort();

    let (port2, _rec2, handle2) = spawn_server(vec![], 600).await;
    let client2 = GoldhenClient::new("127.0.0.1", port2, 100);
    let err = client2.install(&sample_install()).await.unwrap_err();
    assert!(matches!(err, GoldhenError::Timeout { .. }), "got {:?}", err);
    handle2.abort();
}
