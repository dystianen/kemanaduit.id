mod common;

use axum::http::{Method, StatusCode};
use common::{tg_text, TestApp};
use serde_json::json;
use sqlx::PgPool;

const TG: i64 = 7373;

#[sqlx::test(migrations = "./migrations")]
async fn api_split_records_my_share_and_receivables(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(TG, "Ani").await;
    let gid = user.active_group_id;
    let url = format!("/api/groups/{gid}/splits");

    let (status, r) = app
        .request(
            Method::POST,
            &url,
            Some(
                json!({"note": "Makan malam", "amount": 300000, "occurred_on": "2026-12-24",
                        "people": [{"name": "Andi"}, {"name": "Budi", "amount": 150000}]}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{r}");
    assert_eq!(r["my_share"], 75000);
    assert_eq!(r["transaction"]["amount"], 75000);
    assert_eq!(r["debts"][0]["person"], "Andi");
    assert_eq!(r["debts"][0]["amount"], 75000);
    assert_eq!(r["debts"][0]["direction"], "lent");
    assert_eq!(r["debts"][0]["note"], "Patungan: Makan malam");
    assert_eq!(r["debts"][1]["amount"], 150000);

    // Shares that don't add up: nothing saved.
    let (status, _) = app
        .request(
            Method::POST,
            &url,
            Some(
                json!({"note": "x", "amount": 100000, "occurred_on": "2026-12-24",
                        "include_me": false, "people": [{"name": "A", "amount": 10000}]}),
            ),
            Some(&cookie),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM debts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn bot_split_by_count_and_names(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.send_update(tg_text(1, TG, "/start")).await;
    app.bot.take();

    app.send_update(tg_text(2, TG, "makan 300rb dibagi 3"))
        .await;
    let sent = app.bot.take();
    assert!(sent[0].text.starts_with("🍽 Patungan"), "{}", sent[0].text);
    assert!(
        sent[0].text.contains("Bagianmu: Rp100.000"),
        "{}",
        sent[0].text
    );
    assert!(
        sent[0].text.contains("2 teman Rp200.000"),
        "{}",
        sent[0].text
    );
    let spent: i64 = sqlx::query_scalar("SELECT sum(amount)::BIGINT FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(spent, 100_000);

    app.send_update(tg_text(3, TG, "/patungan kado 450rb sama andi, citra"))
        .await;
    let sent = app.bot.take();
    assert!(
        sent[0].text.contains("Andi Rp150.000, Citra Rp150.000"),
        "{}",
        sent[0].text
    );

    app.send_update(tg_text(4, TG, "/patungan")).await;
    assert!(app.bot.take()[0].text.starts_with("Patungan:"));
}
