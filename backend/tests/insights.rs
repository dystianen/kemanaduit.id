mod common;

use axum::http::{Method, StatusCode};
use cash_tracker::telegram::notify;
use chrono::{DateTime, TimeZone, Utc};
use common::{tg_text, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

const TG: i64 = 6262;

fn jakarta(m: u32, day: u32, h: u32) -> DateTime<Utc> {
    let y = if m == 1 { 2027 } else { 2026 };
    Utc.with_ymd_and_hms(y, m, day, h, 0, 0).unwrap() - chrono::Duration::hours(7)
}

async fn add(app: &TestApp, cookie: &str, gid: i64, kind: &str, amount: i64, note: &str, on: &str) {
    let cat: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM categories WHERE group_id = $1 AND kind = $2 \
         AND name = CASE WHEN $2 = 'income' THEN 'Gaji' ELSE 'Makanan & Minuman' END",
    )
    .bind(gid)
    .bind(kind)
    .fetch_optional(&app.pool)
    .await
    .unwrap();
    let (status, body) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": kind, "amount": amount, "note": note, "occurred_on": on, "category_id": cat})),
            Some(cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
}

fn types(v: &Value) -> Vec<String> {
    v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["type"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn insights_compare_with_previous_period(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.set_now(jakarta(12, 31, 12));
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();
    let (user, cookie) = app.login(TG, "Tester").await;
    let gid = user.active_group_id;

    // November: little food.
    add(
        &app,
        &cookie,
        gid,
        "expense",
        100_000,
        "bakso",
        "2026-11-10",
    )
    .await;
    add(
        &app,
        &cookie,
        gid,
        "income",
        5_000_000,
        "gaji",
        "2026-11-25",
    )
    .await;
    // December: more food, a coffee habit, one big purchase.
    for d in ["2026-12-02", "2026-12-05", "2026-12-09", "2026-12-15"] {
        add(&app, &cookie, gid, "expense", 30_000, "Kopi", d).await;
    }
    add(
        &app,
        &cookie,
        gid,
        "expense",
        400_000,
        "bakso",
        "2026-12-12",
    )
    .await;
    add(
        &app,
        &cookie,
        gid,
        "expense",
        1_500_000,
        "sepatu",
        "2026-12-20",
    )
    .await;
    add(
        &app,
        &cookie,
        gid,
        "income",
        5_000_000,
        "gaji",
        "2026-12-25",
    )
    .await;

    let (status, x) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/reports/insights?from=2026-12-01&to=2026-12-31"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{x}");
    assert_eq!(x["prev_from"], "2026-11-01");
    assert_eq!(x["prev_to"], "2026-11-30");
    let t = types(&x);
    for want in [
        "total_change",
        "savings",
        "category_up",
        "top_category",
        "habit",
        "biggest",
    ] {
        assert!(t.contains(&want.to_string()), "{want} missing in {t:?}");
    }
    let habit = x["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["type"] == "habit")
        .unwrap();
    assert_eq!(habit["count"], 4);
    assert_eq!(habit["total"], 120_000);
    let big = x["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["type"] == "biggest")
        .unwrap();
    assert_eq!(big["amount"], 1_500_000);

    // Bot: this period so far.
    app.send_update(tg_text(2, TG, "/insight")).await;
    let sent = app.bot.take();
    assert!(
        sent[0].text.starts_with("📊 Insight periode ini"),
        "{}",
        sent[0].text
    );
    assert!(sent[0].text.contains("tercatat 4 kali"), "{}", sent[0].text);

    // New period on 1 Jan at 08:00: last period's insights, once.
    let st = &app.state;
    let s = notify::tick(st, jakarta(1, 1, 8)).await.unwrap();
    assert_eq!(s.insights, 1);
    let sent = app.bot.take();
    assert!(sent
        .iter()
        .any(|m| m.text.starts_with("📊 Insight periode lalu")));
    assert_eq!(
        notify::tick(st, jakarta(1, 1, 8)).await.unwrap().insights,
        0
    );
}
