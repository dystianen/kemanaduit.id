mod common;

use axum::http::{header, HeaderMap, Method, StatusCode};
use common::{tg_text, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

fn cookie_of(h: &HeaderMap) -> String {
    let raw = h
        .get(header::SET_COOKIE)
        .expect("set-cookie")
        .to_str()
        .unwrap();
    raw.split(';').next().unwrap().to_string()
}

async fn google_login(app: &TestApp, credential: &str) -> (StatusCode, String, Value) {
    let (status, h, body) = app
        .request_full(
            Method::POST,
            "/api/auth/google",
            Some(json!({ "credential": credential, "language": "id-ID" })),
            None,
        )
        .await;
    let cookie = if status == StatusCode::OK {
        cookie_of(&h)
    } else {
        String::new()
    };
    (status, cookie, body)
}

/// Asks for a connect link and returns the `/start …` text the bot would get.
async fn start_text(app: &TestApp, cookie: &str) -> String {
    let (status, body) = app
        .request(Method::POST, "/api/me/telegram-link", None, Some(cookie))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let url = body["url"].as_str().unwrap();
    let payload = url.split("?start=").nth(1).expect("start param");
    assert!(
        url.starts_with("https://t.me/test_bot?start=link_"),
        "{url}"
    );
    assert!(
        payload.len() <= 64,
        "telegram start params max out at 64 chars"
    );
    format!("/start {payload}")
}

#[sqlx::test(migrations = "./migrations")]
async fn google_sign_up_then_sign_in_is_the_same_account(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (status, cookie, me) = google_login(&app, "g-1|ana@mail.com|Ana Putri").await;
    assert_eq!(status, StatusCode::OK, "{me}");
    assert_eq!(me["display_name"], "A*** Pu***", "names are stored masked");
    assert_eq!(me["google_email"], "a***@mail.com", "so are emails");
    assert_eq!(me["telegram_linked"], false);
    assert_eq!(me["groups"].as_array().unwrap().len(), 1, "personal group");

    let (_, _, again) = google_login(&app, "g-1|ana.new@mail.com|Ana").await;
    assert_eq!(again["id"], me["id"]);
    assert_eq!(
        again["google_email"], "an***@mail.com",
        "email follows the account"
    );
    assert_eq!(
        again["display_name"], "A*** Pu***",
        "name is not overwritten"
    );

    let (status, body) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, _, _) = google_login(&app, "garbage").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn google_account_connects_telegram_through_the_bot(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, cookie, me) = google_login(&app, "g-2|budi@mail.com|Budi").await;
    let start = start_text(&app, &cookie).await;

    app.send_update(tg_text(1, 5001, &start)).await;
    let sent = app.bot.take();
    assert!(
        sent[0].text.contains("Telegram terhubung ke akun Bu***"),
        "{}",
        sent[0].text
    );

    let (_, me2) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(me2["id"], me["id"]);
    assert_eq!(me2["telegram_linked"], true);

    // The bot now records into the web account.
    app.send_update(tg_text(2, 5001, "kopi 18rb")).await;
    app.bot.take();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions WHERE created_by = $1")
        .bind(me["id"].as_i64().unwrap())
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(n, 1);

    // A code works once.
    app.send_update(tg_text(3, 5002, &start)).await;
    assert!(app.bot.take()[0].text.contains("kedaluwarsa"));
}

#[sqlx::test(migrations = "./migrations")]
async fn blank_web_account_folds_into_the_telegram_account_with_data(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.send_update(tg_text(1, 6001, "/start")).await;
    app.send_update(tg_text(2, 6001, "makan 25rb")).await;
    app.bot.take();
    let tg_user: i64 = sqlx::query_scalar("SELECT created_by FROM transactions LIMIT 1")
        .fetch_one(&app.pool)
        .await
        .unwrap();

    let (_, cookie, blank) = google_login(&app, "g-3|cici@mail.com|Cici").await;
    let start = start_text(&app, &cookie).await;
    app.send_update(tg_text(3, 6001, &start)).await;
    let sent = app.bot.take();
    assert!(sent[0].text.contains("digabung"), "{}", sent[0].text);

    let gone: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE id = $1")
        .bind(blank["id"].as_i64().unwrap())
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(gone, 0, "the blank account is removed");
    let (status, _) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "its session went with it");

    let (_, _, me) = google_login(&app, "g-3|cici@mail.com|Cici").await;
    assert_eq!(me["id"], tg_user, "Google now opens the Telegram account");
    assert_eq!(me["telegram_linked"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn two_accounts_with_data_are_not_merged(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.send_update(tg_text(1, 7001, "/start")).await;
    app.send_update(tg_text(2, 7001, "makan 25rb")).await;
    app.bot.take();

    let (_, cookie, me) = google_login(&app, "g-4|dodi@mail.com|Dodi").await;
    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{}/transactions", me["active_group_id"]),
            Some(json!({"kind":"expense","amount":5000,"occurred_on":"2026-12-01"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    let start = start_text(&app, &cookie).await;
    app.send_update(tg_text(3, 7001, &start)).await;
    assert!(app.bot.take()[0].text.contains("sudah dipakai"));
    let (_, me2) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(me2["telegram_linked"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_account_connects_google_from_settings(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (user, cookie) = app.login(8001, "Eka").await;
    let (status, me) = app
        .request(
            Method::POST,
            "/api/me/google",
            Some(json!({ "credential": "g-5|eka@mail.com|Eka" })),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{me}");
    assert_eq!(me["google_email"], "e***@mail.com");

    let (_, _, via_google) = google_login(&app, "g-5|eka@mail.com|Eka").await;
    assert_eq!(via_google["id"], user.id);

    let (status, body) = app
        .request(
            Method::POST,
            "/api/me/google",
            Some(json!({ "credential": "g-6|other@mail.com|X" })),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[sqlx::test(migrations = "./migrations")]
async fn config_exposes_the_google_client_id(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, body) = app.request(Method::GET, "/api/config", None, None).await;
    assert_eq!(body["google_client_id"], "test-client");
}
