mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeZone, Utc};
use common::{tg_text_at, TestApp};
use serde_json::{json, Value};
use sqlx::PgPool;

const TG: i64 = 6161;

/// 15 Dec 2026, 10:00 WIB. Period (payday 1) ends 31 Dec: 17 days left.
fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 15, 3, 0, 0).unwrap()
}

async fn setup(app: &TestApp) -> (i64, String) {
    app.set_now(now());
    let (user, cookie) = app.login(TG, "Budi").await;
    let gid = user.active_group_id;
    let (_, w) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/wallets"),
            None,
            Some(&cookie),
        )
        .await;
    let wid = w[0]["id"].as_i64().unwrap();
    // Balance Rp10jt, then Rp3jt of spending over the last 30 days (Rp100rb/day).
    let (s, _) = app
        .request(
            Method::PATCH,
            &format!("/api/groups/{gid}/wallets/{wid}"),
            Some(
                json!({"name": "Tunai", "kind": "cash", "initial_balance": 13000000,
                        "aliases": ["tunai"], "is_default": true}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/transactions"),
            Some(json!({"kind": "expense", "amount": 3000000, "note": "sewa",
                        "occurred_on": "2026-12-01"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    (gid, cookie)
}

async fn ask(app: &TestApp, gid: i64, cookie: &str, query: &str) -> (StatusCode, Value) {
    app.request(
        Method::GET,
        &format!("/api/groups/{gid}/afford?{query}"),
        None,
        Some(cookie),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn api_assesses_a_purchase(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (gid, cookie) = setup(&app).await;

    let (s, a) = ask(&app, gid, &cookie, "amount=800000&item=sepatu").await;
    assert_eq!(s, StatusCode::OK, "{a}");
    assert_eq!(a["balance"], 10_000_000);
    assert_eq!(a["daily_spend"], 100_000);
    assert_eq!(a["days_left"], 17);
    assert_eq!(a["period_end"], "2026-12-31");
    assert_eq!(a["expected_spend"], 1_700_000);
    assert_eq!(a["free_before"], 8_300_000);
    assert_eq!(a["free_after"], 7_500_000);
    assert_eq!(a["verdict"], "yes");
    assert_eq!(a["category"]["name"], "Belanja");
    assert_eq!(a["no_history"], false);

    let (_, a) = ask(&app, gid, &cookie, "amount=5000000&item=hp").await;
    assert_eq!(
        (a["verdict"].clone(), a["reason"].clone()),
        (json!("careful"), json!("big_share"))
    );
    let (_, a) = ask(&app, gid, &cookie, "amount=9000000").await;
    assert_eq!(
        (a["verdict"].clone(), a["reason"].clone()),
        (json!("no"), json!("short"))
    );
    let (_, a) = ask(&app, gid, &cookie, "amount=11000000").await;
    assert_eq!(a["reason"], "no_balance");

    let (s, _) = ask(&app, gid, &cookie, "amount=0").await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "./migrations")]
async fn goals_debts_and_budget_count(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (gid, cookie) = setup(&app).await;
    // Goal: Rp2jt left, deadline in ~2 months -> Rp1jt this period.
    let (s, goal) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/goals"),
            Some(json!({"name": "Liburan", "target_amount": 2000000, "deadline": "2027-02-10"})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    // A goal whose deadline passed plans nothing; it's only flagged.
    app.request(
        Method::POST,
        &format!("/api/groups/{gid}/goals"),
        Some(json!({"name": "Laptop", "target_amount": 57000000, "deadline": "2026-11-01"})),
        Some(&cookie),
    )
    .await;
    // Debt due before the period ends.
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/debts"),
            Some(
                json!({"direction": "borrowed", "person": "Andi", "amount": 500000,
                        "due_on": "2026-12-20"}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    // Shopping budget of Rp1jt.
    let (_, cats) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/categories"),
            None,
            Some(&cookie),
        )
        .await;
    let belanja = cats
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Belanja")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let (s, _) = app
        .request(
            Method::PUT,
            &format!("/api/groups/{gid}/categories/{belanja}/budget"),
            Some(json!({"amount": 1000000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::OK);

    let (_, a) = ask(&app, gid, &cookie, "amount=1200000&item=sepatu").await;
    assert_eq!(a["goals_reserve"], 1_000_000);
    assert_eq!(a["goals"][0]["name"], "Liburan");
    assert_eq!(a["goals"][0]["share"], 1_000_000);
    assert_eq!(a["goals"][1]["name"], "Laptop");
    assert_eq!(a["goals"][1]["overdue"], true);
    assert_eq!(a["goals"][1]["share"], 0);
    assert_eq!(a["debts_due"], 500_000);
    // Goals are not taken off the spendable money.
    assert_eq!(a["free_before"], 7_800_000);
    assert_eq!(a["budget"]["left_after"], -200_000);
    assert_eq!(
        (a["verdict"].clone(), a["reason"].clone()),
        (json!("careful"), json!("over_budget"))
    );

    // Fits the money but eats into the goal share: careful, never "no".
    let (_, a) = ask(&app, gid, &cookie, "amount=7000000&item=kulkas").await;
    assert_eq!(
        (a["verdict"].clone(), a["reason"].clone()),
        (json!("careful"), json!("goals"))
    );
    assert_eq!(a["goals_short"], 200_000);

    // A deposit this period lowers what the goal still needs.
    let goal = goal["id"].as_i64().unwrap();
    let (s, _) = app
        .request(
            Method::POST,
            &format!("/api/groups/{gid}/goals/{goal}/entries"),
            Some(json!({"amount": 400000})),
            Some(&cookie),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let (_, a) = ask(&app, gid, &cookie, "amount=7000000&item=kulkas").await;
    assert_eq!(a["goals"][0]["share"], 600_000);
    assert_eq!(a["goals_short"], 0, "{a}");
    assert_eq!(a["reason"], "big_share", "{a}");
}

async fn say(app: &TestApp, id: i64, text: &str) -> String {
    app.send_update(tg_text_at(id, TG, text, now())).await;
    let sent = app.bot.take();
    assert_eq!(sent.len(), 1, "one reply to {text}");
    sent[0].text.clone()
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_answers_without_recording(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (gid, cookie) = setup(&app).await;

    let r = say(&app, 2, "boleh beli sepatu 800rb?").await;
    assert!(
        r.starts_with("✅ Boleh! Sepatu Rp800.000 masih aman."),
        "{r}"
    );
    assert!(r.contains("Saldo semua kantong: Rp10.000.000"), "{r}");
    assert!(r.contains("17 hari lagi: Rp1.700.000"), "{r}");

    let r = say(&app, 3, "/bolehbeli motor 9jt").await;
    assert!(r.starts_with("❌ Sebaiknya tunda dulu."), "{r}");
    assert!(r.contains("kurang sekitar Rp700.000"), "{r}");
    assert!(r.contains("Bisa dipakai sampai gajian"), "{r}");
    assert!(r.contains("/target motor 9000000"), "{r}");

    let r = say(&app, 4, "/bolehbeli").await;
    assert!(r.contains("Format: /bolehbeli"), "{r}");

    // Nothing was recorded: still the single setup expense.
    let (_, page) = app
        .request(
            Method::GET,
            &format!("/api/groups/{gid}/transactions"),
            None,
            Some(&cookie),
        )
        .await;
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
}
