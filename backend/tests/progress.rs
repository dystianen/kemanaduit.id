mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, TimeZone, Utc};
use common::{tg_text_at, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

const TG: i64 = 7272;

/// Noon in Jakarta (UTC+7) on 2026-12-`day`.
fn jakarta(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 5, 0, 0).unwrap()
}

async fn add_tx(app: &TestApp, gid: i64, cookie: &str) {
    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 10000, "note": "kopi"})),
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
}

async fn progress(app: &TestApp, cookie: &str) -> Value {
    let (status, p) = app
        .request(Method::GET, "/api/me/progress", None, Some(cookie))
        .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    p
}

#[sqlx::test(migrations = "./migrations")]
async fn xp_and_streak_from_recording(pool: PgPool) {
    let app = TestApp::new(pool).await;
    // Monday 21 Dec.
    app.set_now(jakarta(21));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;

    let p = progress(&app, &cookie).await;
    assert_eq!(p["xp"], 0);
    assert_eq!(p["level"], 1);
    assert_eq!(p["streak"], 0);
    assert_eq!(p["week"][0]["state"], "pending");
    assert_eq!(p["week"][6]["state"], "upcoming");

    // 6 records: only 5 earn XP, plus a streak bonus of 2.
    for _ in 0..6 {
        add_tx(&app, gid, &cookie).await;
    }
    let p = progress(&app, &cookie).await;
    assert_eq!(p["xp"], 52);
    assert_eq!(p["streak"], 1);
    assert_eq!(p["today_done"], true);
    assert_eq!(p["next_level_xp"], 100);

    // Tuesday: streak 2 (bonus 4) and level 2.
    app.set_now(jakarta(22));
    add_tx(&app, gid, &cookie).await;
    let p = progress(&app, &cookie).await;
    assert_eq!(p["streak"], 2);
    assert_eq!(p["xp"], 66);

    // Skip Wednesday: Thursday still continues (the week's day off).
    app.set_now(jakarta(24));
    let p = progress(&app, &cookie).await;
    assert_eq!(p["streak"], 2, "{p}");
    add_tx(&app, gid, &cookie).await;
    let p = progress(&app, &cookie).await;
    assert_eq!(p["streak"], 3);
    assert_eq!(p["day_off_used"], true);
    assert_eq!(p["week"][2]["state"], "off");

    // Skip Friday too: only one miss per week is forgiven (the latest), so
    // the streak restarts after Wednesday: Thu + Sat.
    app.set_now(jakarta(26));
    add_tx(&app, gid, &cookie).await;
    let p = progress(&app, &cookie).await;
    assert_eq!(p["streak"], 2);
    assert_eq!(p["best_streak"], 3);
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_reply_shows_xp_and_group_board(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(jakarta(21));
    let (user, cookie) = app.login(TG, "Ani").await;
    app.bot.take();

    app.send_update(tg_text_at(1, TG, "kopi 18rb", jakarta(21)))
        .await;
    let sent = app.bot.take();
    let last = sent.last().unwrap();
    assert!(last.text.contains("✨ +12 XP · 🔥 1 hari"), "{}", last.text);

    app.send_update(tg_text_at(2, TG, "/xp", jakarta(21))).await;
    let sent = app.bot.take();
    assert!(
        sent[0]
            .text
            .starts_with("⭐ Level 1 · Pemula\n12 XP · 88 XP lagi ke level 2"),
        "{}",
        sent[0].text
    );
    assert!(sent[0].text.contains("🔥 Runtutan: 1 hari"));

    // Group board: level and streak per member, no amounts.
    let (status, board) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/progress", user.active_group_id),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(board[0]["display_name"], "Ani");
    assert_eq!(board[0]["streak"], 1);
    assert_eq!(board[0]["today_done"], true);

    let (_, other) = app.login(TG + 1, "Budi").await;
    let (status, _) = app
        .request(
            Method::GET,
            &format!("/api/groups/{}/progress", user.active_group_id),
            None,
            Some(&other),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn savings_and_bills_earn_bonus(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.set_now(jakarta(21));
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;

    let (_, g) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/goals"),
            Some(json!({"name": "Liburan", "target_amount": 1000000})),
            Some(&cookie),
        )
        .await;
    let goal = g["id"].as_i64().unwrap();
    for _ in 0..2 {
        let (status, body) = app
            .request(
                Method::POST,
                &format!("/api/groups/{gid}/goals/{goal}/entries"),
                Some(json!({"amount": 50000})),
                Some(&cookie),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    // One saving bonus per goal per day + streak bonus.
    assert_eq!(progress(&app, &cookie).await["xp"], 17);

    let (_, r) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/recurring"),
            Some(
                json!({"kind": "expense", "amount": 500000, "note": "Kredivo",
                        "frequency": "monthly", "next_on": "2026-12-25", "auto_record": false}),
            ),
            Some(&cookie),
        )
        .await;
    let rid = r["id"].as_i64().unwrap();
    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/recurring/{rid}/record"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(progress(&app, &cookie).await["xp"], 27);
}
