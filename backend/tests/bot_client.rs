use std::sync::{Arc, Mutex};

use axum::{
    body::Bytes,
    extract::{OriginalUri, State},
    routing::post,
    Json, Router,
};
use cash_tracker::telegram::client::{BotApi, HttpBotApi, InlineButton};
use serde_json::{json, Value};

const TOKEN: &str = "123456:SECRET-TOKEN-VALUE";

#[tokio::test]
async fn http_error_does_not_leak_token() {
    let api = HttpBotApi::with_base_url(TOKEN, "http://127.0.0.1:9");
    let e = api.send_message(1, "hi", None).await.unwrap_err();
    let msg = format!("{e:#}");
    assert!(!msg.contains(TOKEN), "token leaked: {msg}");
    assert!(!msg.contains("SECRET-TOKEN-VALUE"), "token leaked: {msg}");
    let e = api.get_updates(0, 0).await.unwrap_err();
    assert!(!format!("{e:#}").contains("SECRET-TOKEN-VALUE"));
}

#[tokio::test]
async fn https_unreachable_errors_without_panic() {
    let api = HttpBotApi::with_base_url(TOKEN, "https://127.0.0.1:9");
    let e = api.send_message(1, "hi", None).await.unwrap_err();
    assert!(!format!("{e:#}").contains("SECRET-TOKEN-VALUE"));
}

#[tokio::test]
async fn tls_handshake_attempt_errors_without_panic() {
    // A listener that accepts and replies with garbage forces rustls to start
    // a real handshake (client config + crypto provider in use).
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        use tokio::io::AsyncWriteExt;
        while let Ok((mut s, _)) = listener.accept().await {
            let _ = s.write_all(b"not tls").await;
        }
    });
    let api = HttpBotApi::with_base_url(TOKEN, &format!("https://127.0.0.1:{port}"));
    let e = api.send_message(1, "hi", None).await.unwrap_err();
    assert!(!format!("{e:#}").contains("SECRET-TOKEN-VALUE"));
}

type Captured = Arc<Mutex<Vec<(String, Value)>>>;

async fn capture(
    State(seen): State<Captured>,
    OriginalUri(uri): OriginalUri,
    body: Bytes,
) -> Json<Value> {
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    seen.lock().unwrap().push((uri.path().to_string(), v));
    Json(json!({"ok": true, "result": {"message_id": 4321, "chat": {"id": 1}}}))
}

#[tokio::test]
async fn send_message_request_shape() {
    let seen: Captured = Arc::default();
    let app = Router::new()
        .route("/{*path}", post(capture))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await });

    let api = HttpBotApi::with_base_url(TOKEN, &format!("http://127.0.0.1:{port}"));
    let kb = vec![vec![
        InlineButton::Callback {
            text: "Hapus".into(),
            data: "td:7".into(),
        },
        InlineButton::Url {
            text: "Buka".into(),
            url: "https://example.test/x".into(),
        },
    ]];
    let id = api.send_message(99, "halo", Some(kb)).await.unwrap();
    assert_eq!(id, 4321);

    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 1);
    let (path, body) = &seen[0];
    assert_eq!(path, &format!("/bot{TOKEN}/sendMessage"));
    assert_eq!(body["chat_id"], 99);
    assert_eq!(body["text"], "halo");
    assert!(body.get("parse_mode").is_none(), "{body}");
    let row = &body["reply_markup"]["inline_keyboard"][0];
    assert_eq!(row[0]["text"], "Hapus");
    assert_eq!(row[0]["callback_data"], "td:7");
    assert_eq!(row[1]["url"], "https://example.test/x");
}
