use cash_tracker::telegram::client::{BotApi, HttpBotApi};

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
