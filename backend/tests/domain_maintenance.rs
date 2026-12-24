mod common;

use cash_tracker::domain::maintenance;
use common::TestApp;
use sqlx::PgPool;

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn prune_removes_only_stale_rows(pool: PgPool) {
    common::identity_schema(&pool).await;
    let app = TestApp::new(pool.clone()).await;
    let (user, _cookie) = app.login(1, "Anto").await; // one live session
    let uid = user.id;
    let gid = user.active_group_id;

    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES \
         ('s-old', $1, now() - interval '1 minute')",
    )
    .bind(uid)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO magic_links (token_hash, user_id, expires_at, used_at) VALUES \
         ('m-live', $1, now() + interval '10 minutes', NULL), \
         ('m-used-recent', $1, now() - interval '1 day', now() - interval '1 day'), \
         ('m-used-old', $1, now() + interval '1 minute', now() - interval '8 days'), \
         ('m-expired-old', $1, now() - interval '8 days', NULL)",
    )
    .bind(uid)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO tg_updates (update_id, received_at) VALUES \
         (1, now() - interval '8 days'), (2, now() - interval '1 day')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO pending_prompts (user_id, group_id, kind, payload, expires_at) VALUES \
         ($1, $2, 'category', '{}'::jsonb, now() - interval '1 minute'), \
         ($1, $2, 'category', '{}'::jsonb, now() + interval '1 hour')",
    )
    .bind(uid)
    .bind(gid)
    .execute(&pool)
    .await
    .unwrap();

    let stats = maintenance::prune(&pool).await.unwrap();
    assert_eq!(stats.sessions, 1);
    assert_eq!(stats.magic_links, 2);
    assert_eq!(stats.tg_updates, 1);
    assert_eq!(stats.pending_prompts, 1);

    assert_eq!(count(&pool, "sessions").await, 1);
    let left: Vec<String> =
        sqlx::query_scalar("SELECT token_hash FROM magic_links ORDER BY token_hash")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(left, vec!["m-live", "m-used-recent"]);
    assert_eq!(count(&pool, "tg_updates").await, 1);
    assert_eq!(count(&pool, "pending_prompts").await, 1);

    let again = maintenance::prune(&pool).await.unwrap();
    assert_eq!(again.total(), 0);
}
