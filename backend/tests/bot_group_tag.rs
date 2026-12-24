mod common;

use axum::http::Method;
use common::{tg_text, TestApp};
use serde_json::json;
use sqlx::PgPool;

const TG: i64 = 5151;

async fn group_of_last_tx(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT group_id FROM transactions ORDER BY id DESC LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn hashtag_records_into_that_group_only(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (user, cookie) = app.login(TG, "Ani").await;
    let (_, g) = app
        .request(
            Method::POST,
            "/api/groups",
            Some(json!({"name": "Keluarga Ani"})),
            Some(&cookie),
        )
        .await;
    let family = g["id"].as_i64().unwrap();
    let personal = user.active_group_id;
    // Creating a group may switch to it; start from the personal one.
    app.request(
        Method::PUT,
        "/api/me/active-group",
        Some(json!({"group_id": personal})),
        Some(&cookie),
    )
    .await;

    app.send_update(tg_text(1, TG, "bakso 20rb #keluarga"))
        .await;
    let sent = app.bot.take();
    assert!(sent[0].text.contains("Keluarga Ani"), "{}", sent[0].text);
    assert_eq!(group_of_last_tx(&pool).await, family);

    // The active group did not change.
    app.send_update(tg_text(2, TG, "kopi 18rb")).await;
    app.bot.take();
    assert_eq!(group_of_last_tx(&pool).await, personal);

    // A tag on a command works too.
    app.send_update(tg_text(3, TG, "/hari #keluarga")).await;
    let sent = app.bot.take();
    assert!(sent[0].text.contains("20.000"), "{}", sent[0].text);

    // Unknown tag: nothing recorded, the groups are listed.
    app.send_update(tg_text(4, TG, "sate 30rb #arisan")).await;
    let sent = app.bot.take();
    assert!(sent[0].text.contains("#arisan"));
    assert!(sent[0].text.contains("#keluargaani"));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);

    // A lone tag switches the active group.
    app.send_update(tg_text(5, TG, "#keluarga")).await;
    app.bot.take();
    app.send_update(tg_text(6, TG, "bakso 15rb")).await;
    app.bot.take();
    assert_eq!(group_of_last_tx(&pool).await, family);
    app.send_update(tg_text(7, TG, "bakso 10rb #pribadi")).await;
    app.bot.take();
    assert_eq!(group_of_last_tx(&pool).await, personal);
}
