mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use base64::{engine::general_purpose::STANDARD, Engine};
use cash_tracker::{
    ai::{FakeReceiptReader, ReceiptDraft},
    telegram::client::SentKind,
};
use chrono::{TimeZone, Utc};
use common::{fake_receipt, tg_photo, tg_text, TestApp};
use serde_json::json;
use sqlx::PgPool;

const TG: i64 = 9191;

async fn app_with(pool: PgPool, draft: Option<ReceiptDraft>) -> TestApp {
    let app = TestApp::with_reader(pool, Some(Arc::new(FakeReceiptReader(draft)))).await;
    // 2026-12-24 12:00 WIB.
    app.set_now(Utc.with_ymd_and_hms(2026, 12, 24, 5, 0, 0).unwrap());
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app
}

async fn last_tx(pool: &PgPool) -> (i64, String, chrono::NaiveDate, Option<String>, String) {
    sqlx::query_as(
        "SELECT t.amount, t.note, t.occurred_on, c.name, w.name FROM transactions t \
         LEFT JOIN categories c ON c.id = t.category_id JOIN wallets w ON w.id = t.wallet_id \
         ORDER BY t.id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn photo_is_recorded_as_one_expense(pool: PgPool) {
    let app = app_with(pool.clone(), Some(fake_receipt())).await;
    app.send_update(tg_photo(2, TG, None)).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(sent[0].kind, SentKind::Send);
    assert_eq!(sent[0].text, "🧾 Membaca struk…");
    assert_eq!(sent[1].kind, SentKind::Edit);
    assert_eq!(sent[1].message_id, sent[0].message_id);
    assert!(
        sent[1].text.starts_with("🧾 Dari struk\n"),
        "{}",
        sent[1].text
    );
    assert!(sent[1].text.contains("Rp48.500"), "{}", sent[1].text);
    assert!(
        sent[1].text.contains("\n📅 23 Des\n"),
        "the receipt's own date is shown: {}",
        sent[1].text
    );
    assert!(sent[1].kb.is_some(), "change category / delete buttons");

    let (amount, note, date, cat, _) = last_tx(&pool).await;
    assert_eq!(amount, 48_500);
    assert_eq!(note, "Indomaret Fatmawati");
    assert_eq!(date, chrono::NaiveDate::from_ymd_opt(2026, 12, 23).unwrap());
    assert_eq!(cat.as_deref(), Some("Belanja"));
}

#[sqlx::test(migrations = "./migrations")]
async fn caption_picks_the_wallet_and_old_dates_fall_back_to_today(pool: PgPool) {
    let draft = ReceiptDraft {
        date: chrono::NaiveDate::from_ymd_opt(2020, 1, 1),
        ..fake_receipt()
    };
    let app = app_with(pool.clone(), Some(draft)).await;
    sqlx::query(
        "INSERT INTO wallets (group_id, name, kind, aliases) \
         SELECT id, 'GoPay', 'ewallet', ARRAY['gopay'] FROM groups",
    )
    .execute(&pool)
    .await
    .unwrap();
    app.send_update(tg_photo(2, TG, Some("pakai gopay"))).await;
    app.bot.take();
    let (_, _, date, _, wallet) = last_tx(&pool).await;
    assert_eq!(wallet, "GoPay");
    assert_eq!(date, chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_category_asks_like_a_text_entry(pool: PgPool) {
    let draft = ReceiptDraft {
        merchant: Some("Toko Sinar Jaya".into()),
        category: None,
        ..fake_receipt()
    };
    let app = app_with(pool.clone(), Some(draft)).await;
    app.send_update(tg_photo(2, TG, None)).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].kind, SentKind::Edit);
    assert!(sent[1].text.contains("Toko Sinar Jaya"), "{}", sent[1].text);
    assert!(sent[1].kb.is_some(), "category picker");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "saved only after a category is picked");
}

#[sqlx::test(migrations = "./migrations")]
async fn unreadable_failed_and_not_a_receipt(pool: PgPool) {
    let app = app_with(
        pool.clone(),
        Some(ReceiptDraft {
            total: None,
            ..fake_receipt()
        }),
    )
    .await;
    app.send_update(tg_photo(2, TG, None)).await;
    let sent = app.bot.take();
    assert!(
        sent[1].text.starts_with("Aku tidak menemukan total"),
        "{sent:?}"
    );

    let app = app_with(
        pool.clone(),
        Some(ReceiptDraft {
            is_receipt: false,
            ..fake_receipt()
        }),
    )
    .await;
    app.send_update(tg_photo(3, TG, None)).await;
    assert!(app.bot.take()[1]
        .text
        .starts_with("Aku tidak menemukan total"));

    let app = app_with(pool.clone(), None).await;
    app.send_update(tg_photo(4, TG, None)).await;
    assert!(app.bot.take()[1]
        .text
        .starts_with("Maaf, struknya gagal dibaca"));

    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn disabled_and_daily_limit(pool: PgPool) {
    let app = TestApp::with_reader(pool.clone(), None).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    app.send_update(tg_photo(2, TG, None)).await;
    assert!(app.bot.take()[0].text.starts_with("Scan struk belum aktif"));

    let app = app_with(pool.clone(), Some(fake_receipt())).await;
    sqlx::query(
        "INSERT INTO receipt_scans (user_id, created_at) \
         SELECT u.id, $1 FROM users u, generate_series(1, 30)",
    )
    .bind(Utc.with_ymd_and_hms(2026, 12, 24, 1, 0, 0).unwrap())
    .execute(&pool)
    .await
    .unwrap();
    app.send_update(tg_photo(3, TG, None)).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].text.starts_with("Batas scan struk"));
}

#[sqlx::test(migrations = "./migrations")]
async fn api_scan_returns_a_draft_without_saving(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let path = format!("/api/groups/{}/receipts/scan", user.active_group_id);
    let image = STANDARD.encode(b"fake-image");

    let (s, v) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"image": image, "mime": "image/jpeg"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["draft"]["amount"], 48500);
    assert_eq!(v["draft"]["note"], "Indomaret Fatmawati");
    assert!(v["draft"]["category_id"].is_i64());
    assert_eq!(v["merchant"], "Indomaret Fatmawati");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);

    let (s, _) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"image": "%%%", "mime": "image/jpeg"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"image": image, "mime": "application/pdf"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let off = TestApp::with_reader(pool.clone(), None).await;
    let (s, v) = off
        .request(
            Method::POST,
            &path,
            Some(json!({"image": image, "mime": "image/jpeg"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE, "{v}");

    sqlx::query(
        "INSERT INTO receipt_scans (user_id, created_at) \
         SELECT $1, now() FROM generate_series(1, 30)",
    )
    .bind(user.id)
    .execute(&pool)
    .await
    .unwrap();
    let (s, _) = app
        .request(
            Method::POST,
            &path,
            Some(json!({"image": image, "mime": "image/jpeg"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
}
