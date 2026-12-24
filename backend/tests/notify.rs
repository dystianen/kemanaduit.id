mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::telegram::notify::{self, TickStats};
use chrono::{DateTime, TimeZone, Utc};
use common::{tg_text, TestApp};
use serde_json::json;
use sqlx::PgPool;

const TG: i64 = 7070;

async fn start(app: &TestApp) {
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
}

async fn user_id(pool: &PgPool) -> i64 {
    let idx = cash_tracker::crypto::Crypto::for_tests().blind_index("telegram_id", &TG.to_string());
    sqlx::query_scalar("SELECT id FROM users WHERE telegram_id_idx = $1")
        .bind(idx)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// 2026-12-21 is a Monday. `h` is the Jakarta (UTC+7) local hour.
fn jakarta(day: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, h, 0, 0).unwrap() - chrono::Duration::hours(7)
}

#[sqlx::test(migrations = "./migrations")]
async fn budget_command_sets_lists_and_alerts(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(24, 12));
    start(&app).await;

    app.send_update(tg_text(2, TG, "/budget")).await;
    assert!(app.bot.take()[0].text.starts_with("Belum ada budget"));

    app.send_update(tg_text(3, TG, "/budget makanan & minuman 100rb"))
        .await;
    let sent = app.bot.take();
    assert_eq!(
        sent[0].text,
        "✅ Budget Makanan & Minuman diatur ke Rp100.000 per bulan."
    );

    // 70% → no alert.
    app.send_update(tg_text(4, TG, "kopi 70rb")).await;
    assert!(!app.bot.take()[0].text.contains("Budget"));
    // 85% → 80% alert, once.
    app.send_update(tg_text(5, TG, "kopi 15rb")).await;
    let t = app.bot.take()[0].text.clone();
    assert!(
        t.contains("🟠 Budget 🍜 Makanan & Minuman sudah terpakai 80%"),
        "{t}"
    );
    app.send_update(tg_text(6, TG, "kopi 5rb")).await;
    assert!(!app.bot.take()[0].text.contains("🟠"));
    // 110% → 100% alert.
    app.send_update(tg_text(7, TG, "kopi 20rb")).await;
    let t = app.bot.take()[0].text.clone();
    assert!(
        t.contains("🔴 Budget 🍜 Makanan & Minuman sudah habis"),
        "{t}"
    );

    app.send_update(tg_text(8, TG, "/budget")).await;
    let t = app.bot.take()[0].text.clone();
    assert!(
        t.contains("Rp110.000 / Rp100.000 (110%), lewat budget"),
        "{t}"
    );

    app.send_update(tg_text(9, TG, "/budget makanan & minuman off"))
        .await;
    assert_eq!(
        app.bot.take()[0].text,
        "✅ Budget Makanan & Minuman dihapus."
    );

    app.send_update(tg_text(10, TG, "/budget gaji 1jt")).await;
    let t = app.bot.take()[0].text.clone();
    assert!(
        t.contains("pengeluaran") || t.contains("tidak ditemukan"),
        "{t}"
    );
    app.send_update(tg_text(11, TG, "/budget nggakada 1jt"))
        .await;
    assert!(app.bot.take()[0].text.contains("tidak ditemukan"));
    app.send_update(tg_text(12, TG, "/budget makan")).await;
    assert!(app.bot.take()[0].text.starts_with("Format"));
}

#[sqlx::test(migrations = "./migrations")]
async fn budget_api_and_report(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let cats: Vec<(i64, String)> =
        sqlx::query_as("SELECT id, kind FROM categories WHERE group_id = $1 ORDER BY id")
            .bind(gid)
            .fetch_all(&pool)
            .await
            .unwrap();
    let expense = cats.iter().find(|c| c.1 == "expense").unwrap().0;
    let income = cats.iter().find(|c| c.1 == "income").unwrap().0;

    let path = format!("/api/groups/{gid}/categories/{expense}/budget");
    let (s, v) = app
        .request(
            Method::PUT,
            &path,
            Some(json!({"amount": 500000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["monthly_budget"], 500000);

    let (s, _) = app
        .request(
            Method::PUT,
            &path,
            Some(json!({"amount": 0})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = app
        .request(
            Method::PUT,
            &format!("/api/groups/{gid}/categories/{income}/budget"),
            Some(json!({"amount": 1000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 200000, "category_id": expense, "occurred_on": "2026-12-10"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, v) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/reports/budgets?from=2026-12-01&to=2026-12-31"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v[0]["budget"], 500000);
    assert_eq!(v[0]["spent"], 200000);

    let (s, v) = app
        .request(
            Method::PUT,
            &path,
            Some(json!({"amount": null})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["monthly_budget"].is_null());

    // Outsiders cannot set budgets.
    let (_, other) = app.login(TG + 1, "Lain").await;
    let (s, _) = app
        .request(
            Method::PUT,
            &path,
            Some(json!({"amount": 1000})),
            Some(&other),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn reminder_settings_via_api_and_bot(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    let (_, cookie) = app.login(TG, "Tester").await;

    let (s, v) = app
        .request(Method::GET, "/api/me", None, Some(&cookie))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["reminder_enabled"], true);
    assert_eq!(v["reminder_hour"], 20);
    assert_eq!(v["weekly_summary"], true);

    let (s, v) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"reminder_hour": 21, "weekly_summary": false})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["reminder_hour"], 21);
    assert_eq!(v["weekly_summary"], false);
    let (s, _) = app
        .request(
            Method::PATCH,
            "/api/me",
            Some(json!({"reminder_hour": 24})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    app.send_update(tg_text(2, TG, "/pengingat off")).await;
    assert!(app.bot.take()[0].text.contains("Harian: mati"));
    app.send_update(tg_text(3, TG, "/pengingat 19:30")).await;
    assert!(app.bot.take()[0].text.contains("Harian: nyala (19:00)"));
    app.send_update(tg_text(4, TG, "/pengingat mingguan on"))
        .await;
    assert!(app.bot.take()[0]
        .text
        .contains("Ringkasan mingguan (Senin pagi): nyala"));
    app.send_update(tg_text(5, TG, "/pengingat 99")).await;
    assert!(app.bot.take()[0].text.starts_with("Tulis jamnya"));
}

#[sqlx::test(migrations = "./migrations")]
async fn daily_reminder_only_when_nothing_recorded(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    let st = &app.state;

    // Wrong hour: nothing.
    assert_eq!(
        notify::tick(st, jakarta(22, 19)).await.unwrap(),
        TickStats::default()
    );
    // 20:00 local, nothing recorded → one reminder, sent once.
    let s = notify::tick(st, jakarta(22, 20)).await.unwrap();
    assert_eq!(s.reminders, 1);
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].chat_id, TG);
    assert!(sent[0].text.starts_with("📝 Hari ini belum ada catatan."));
    assert_eq!(
        notify::tick(st, jakarta(22, 20)).await.unwrap().reminders,
        0
    );

    // Next day with a transaction recorded → no reminder.
    app.set_now(jakarta(23, 12));
    app.send_update(tg_text(9, TG, "kopi 18rb")).await;
    app.bot.take();
    assert_eq!(
        notify::tick(st, jakarta(23, 20)).await.unwrap().reminders,
        0
    );
    assert!(app.bot.take().is_empty());

    // Turned off → nothing.
    let uid = user_id(&pool).await;
    sqlx::query("UPDATE users SET reminder_enabled = false WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        notify::tick(st, jakarta(24, 20)).await.unwrap().reminders,
        0
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn weekly_summary_on_monday_morning(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    start(&app).await;
    let st = &app.state;
    let uid = user_id(&pool).await;
    // Only the weekly summary for this test.
    sqlx::query("UPDATE users SET reminder_enabled = false WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await
        .unwrap();

    // No data last week → nothing sent (but claimed).
    assert_eq!(notify::tick(st, jakarta(21, 8)).await.unwrap().weekly, 0);

    // Week of 7–13 Dec: 100rb; week of 14–20 Dec: 150rb.
    app.set_now(jakarta(10, 12));
    app.send_update(tg_text(2, TG, "kopi 100rb")).await;
    app.set_now(jakarta(16, 12));
    app.send_update(tg_text(3, TG, "kopi 150rb")).await;
    app.send_update(tg_text(4, TG, "+1jt gaji")).await;
    app.bot.take();
    sqlx::query("UPDATE users SET last_weekly_on = NULL WHERE id = $1")
        .bind(uid)
        .execute(&pool)
        .await
        .unwrap();

    // Sunday 08:00 → nothing; Monday 07:00 → nothing; Monday 08:00 → summary.
    assert_eq!(notify::tick(st, jakarta(20, 8)).await.unwrap().weekly, 0);
    assert_eq!(notify::tick(st, jakarta(21, 7)).await.unwrap().weekly, 0);
    assert_eq!(notify::tick(st, jakarta(21, 8)).await.unwrap().weekly, 1);
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1);
    let t = &sent[0].text;
    assert!(
        t.starts_with("📅 Ringkasan minggu lalu\n14 Des – 20 Des 2026"),
        "{t}"
    );
    assert!(t.contains("Pengeluaran: Rp150.000"), "{t}");
    assert!(t.contains("Pemasukan: Rp1.000.000"), "{t}");
    assert!(t.contains("naik 50%"), "{t}");
    assert!(t.contains("1. 🍜 Makanan & Minuman: Rp150.000"), "{t}");
    // Once per Monday.
    assert_eq!(notify::tick(st, jakarta(21, 8)).await.unwrap().weekly, 0);
}
