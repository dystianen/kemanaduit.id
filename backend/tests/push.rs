mod common;

use axum::http::{header, Method, StatusCode};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use cash_tracker::telegram::notify;
use chrono::{DateTime, TimeZone, Utc};
use common::TestApp;
use serde_json::{json, Value};
use sqlx::PgPool;

/// 2026-12-22, `h` local Jakarta hour.
fn jakarta(day: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, h, 0, 0).unwrap() - chrono::Duration::hours(7)
}

/// A Google-only account (no Telegram), like a new web sign-up.
async fn google_user(app: &TestApp, sub: &str) -> (i64, String) {
    let (status, h, body) = app
        .request_full(
            Method::POST,
            "/api/auth/google",
            Some(json!({ "credential": format!("{sub}|{sub}@mail.com|Sari Dewi"), "language": "id-ID" })),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let cookie = h
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    (body["id"].as_i64().unwrap(), cookie)
}

fn subscription(endpoint: &str) -> Value {
    json!({
        "endpoint": endpoint,
        "keys": { "p256dh": B64.encode([4u8; 65]), "auth": B64.encode([9u8; 16]) },
    })
}

async fn subscribe(app: &TestApp, cookie: &str, endpoint: &str) -> StatusCode {
    app.request(
        Method::POST,
        "/api/me/push",
        Some(subscription(endpoint)),
        Some(cookie),
    )
    .await
    .0
}

async fn owners(pool: &PgPool) -> Vec<(String, i64)> {
    sqlx::query_as("SELECT endpoint, user_id FROM push_subscriptions ORDER BY endpoint")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn config_exposes_the_public_key(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, body) = app.request(Method::GET, "/api/config", None, None).await;
    assert_eq!(body["vapid_public_key"], "test-vapid-public-key");
}

#[sqlx::test(migrations = "./migrations")]
async fn devices_subscribe_move_between_accounts_and_unsubscribe(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (a, cookie_a) = google_user(&app, "g-a").await;
    let (b, cookie_b) = google_user(&app, "g-b").await;

    let (status, body) = app
        .request(
            Method::POST,
            "/api/me/push",
            Some(json!({"endpoint": "https://push.example/1", "keys": {"p256dh": "abc", "auth": "x"}})),
            Some(&cookie_a),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["message"],
        "Data notifikasi dari browser tidak valid. Coba aktifkan lagi."
    );
    assert_eq!(
        subscribe(&app, &cookie_a, "http://push.example/1").await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "https only"
    );

    assert_eq!(
        subscribe(&app, &cookie_a, "https://push.example/1").await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        subscribe(&app, &cookie_a, "https://push.example/1").await,
        StatusCode::NO_CONTENT,
        "idempotent"
    );
    assert_eq!(
        owners(&pool).await,
        vec![("https://push.example/1".into(), a)]
    );

    // Same browser, other account signed in: the device now belongs to that account.
    subscribe(&app, &cookie_b, "https://push.example/1").await;
    assert_eq!(
        owners(&pool).await,
        vec![("https://push.example/1".into(), b)]
    );

    let (status, _) = app
        .request(
            Method::POST,
            "/api/me/push/unsubscribe",
            Some(json!({"endpoint": "https://push.example/1"})),
            Some(&cookie_b),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(owners(&pool).await.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_notification_goes_to_every_device_and_drops_expired_ones(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (uid, cookie) = google_user(&app, "g-a").await;
    subscribe(&app, &cookie, "https://push.example/phone").await;
    subscribe(&app, &cookie, "https://push.example/laptop").await;
    app.push
        .gone
        .lock()
        .unwrap()
        .push("https://push.example/laptop".into());

    let (status, body) = app
        .request(Method::POST, "/api/me/push/test", None, Some(&cookie))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["sent"], 1);
    let sent = app.push.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "https://push.example/phone");
    assert_eq!(sent[0].1.title, "Notifikasi aktif ✅");
    assert_eq!(
        owners(&pool).await,
        vec![("https://push.example/phone".into(), uid)]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn google_only_user_gets_the_daily_reminder_by_push(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (uid, cookie) = google_user(&app, "g-a").await;
    sqlx::query("UPDATE users SET timezone = 'Asia/Jakarta', reminder_hour = 20 WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await
        .unwrap();

    // No device yet: nothing to send, not even counted.
    assert_eq!(
        notify::tick(&app.state, jakarta(22, 20))
            .await
            .unwrap()
            .reminders,
        0
    );

    subscribe(&app, &cookie, "https://push.example/phone").await;
    let s = notify::tick(&app.state, jakarta(23, 20)).await.unwrap();
    assert_eq!(s.reminders, 1);
    let sent = app.push.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].1.title, "📝 Hari ini belum ada catatan");
    assert_eq!(sent[0].1.url, "/dashboard/transactions?new=1");
    assert_eq!(sent[0].1.tag, "daily-reminder");
    assert!(app.bot.take().is_empty(), "no Telegram for this account");

    // Once a day.
    notify::tick(&app.state, jakarta(23, 20)).await.unwrap();
    assert_eq!(app.push.sent().len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn budget_alert_from_the_web_arrives_by_push(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(24, 12));
    let (uid, cookie) = google_user(&app, "g-a").await;
    subscribe(&app, &cookie, "https://push.example/phone").await;
    let gid: i64 = sqlx::query_scalar("SELECT active_group_id FROM users WHERE id = $1")
        .bind(uid)
        .fetch_one(&pool)
        .await
        .unwrap();
    let food: i64 = sqlx::query_scalar(
        "SELECT id FROM categories WHERE group_id = $1 AND kind = 'expense' ORDER BY id LIMIT 1",
    )
    .bind(gid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (s, _) = app
        .request(
            Method::PUT,
            &format!("/api/groups/{gid}/categories/{food}/budget"),
            Some(json!({"amount": 100000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);

    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 85000, "category_id": food, "occurred_on": "2026-12-24"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    // The alert is sent in the background after the response.
    for _ in 0..50 {
        if !app.push.sent().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let sent = app.push.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(
        sent[0].1.title.starts_with("🟠 Budget") && sent[0].1.title.ends_with("terpakai 80%"),
        "{}",
        sent[0].1.title
    );
    assert_eq!(sent[0].1.body, "Rp85.000 dari Rp100.000 periode ini.");
    assert_eq!(sent[0].1.tag, format!("budget-{food}"));
}

#[sqlx::test(migrations = "./migrations")]
async fn telegram_and_push_users_pick_where_reminders_go(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(8181, "Budi").await;
    sqlx::query("UPDATE users SET timezone = 'Asia/Jakarta', reminder_hour = 20 WHERE id = $1")
        .bind(user.id)
        .execute(&pool)
        .await
        .unwrap();
    subscribe(&app, &cookie, "https://push.example/phone").await;
    app.bot.take();

    // Default: Telegram only, no double reminder.
    notify::tick(&app.state, jakarta(22, 20)).await.unwrap();
    assert_eq!(app.bot.take().len(), 1);
    assert!(app.push.sent().is_empty());

    let set = |via: &'static str| {
        let app = &app;
        let cookie = cookie.clone();
        async move {
            let (s, me) = app
                .request(
                    Method::PATCH,
                    "/api/me",
                    Some(json!({ "notify_via": via })),
                    Some(&cookie),
                )
                .await;
            assert_eq!(s, StatusCode::OK, "{me}");
            assert_eq!(me["notify_via"], via);
        }
    };

    set("push").await;
    notify::tick(&app.state, jakarta(23, 20)).await.unwrap();
    assert!(app.bot.take().is_empty());
    assert_eq!(app.push.sent().len(), 1);

    set("both").await;
    notify::tick(&app.state, jakarta(24, 20)).await.unwrap();
    assert_eq!(app.bot.take().len(), 1);
    assert_eq!(app.push.sent().len(), 2);

    // "push" with no device left falls back to Telegram.
    set("push").await;
    sqlx::query("DELETE FROM push_subscriptions")
        .execute(&pool)
        .await
        .unwrap();
    notify::tick(&app.state, jakarta(25, 20)).await.unwrap();
    assert_eq!(app.bot.take().len(), 1);

    let (s, _) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({ "notify_via": "sms" })),
            Some(&cookie),
        )
        .await;
    assert!(s.is_client_error());
}
