//! Web Push subscriptions (one per device) and delivery to all of a user's devices.

use sqlx::PgPool;

use crate::{
    error::AppResult,
    push::{Delivery, Notification, PushSender, Subscription},
};

/// Devices kept per account; the oldest are dropped beyond this.
const MAX_PER_USER: i64 = 10;

/// Saves this device for `user_id`. An endpoint already saved (same device, maybe another
/// account before) moves to this user with the new keys.
pub async fn upsert(pool: &PgPool, user_id: i64, sub: &Subscription) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO push_subscriptions (user_id, endpoint, p256dh, auth) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (endpoint) DO UPDATE SET user_id = EXCLUDED.user_id, \
           p256dh = EXCLUDED.p256dh, auth = EXCLUDED.auth",
    )
    .bind(user_id)
    .bind(&sub.endpoint)
    .bind(&sub.p256dh)
    .bind(&sub.auth)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM push_subscriptions WHERE user_id = $1 AND id NOT IN ( \
           SELECT id FROM push_subscriptions WHERE user_id = $1 \
           ORDER BY created_at DESC, id DESC LIMIT $2)",
    )
    .bind(user_id)
    .bind(MAX_PER_USER)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove(pool: &PgPool, user_id: i64, endpoint: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM push_subscriptions WHERE user_id = $1 AND endpoint = $2")
        .bind(user_id)
        .bind(endpoint)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list(pool: &PgPool, user_id: i64) -> AppResult<Vec<Subscription>> {
    let rows: Vec<(String, Vec<u8>, Vec<u8>)> = sqlx::query_as(
        "SELECT endpoint, p256dh, auth FROM push_subscriptions WHERE user_id = $1 ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(endpoint, p256dh, auth)| Subscription {
            endpoint,
            p256dh,
            auth,
        })
        .collect())
}

/// Whether the user has push turned on on at least one device.
pub async fn has_any(pool: &PgPool, user_id: i64) -> AppResult<bool> {
    Ok(
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM push_subscriptions WHERE user_id = $1)")
            .bind(user_id)
            .fetch_one(pool)
            .await?,
    )
}

/// Sends to every device of the user; expired subscriptions are removed. Returns how many
/// devices accepted it. Failures are logged, never returned.
pub async fn send_to_user(
    pool: &PgPool,
    sender: &dyn PushSender,
    user_id: i64,
    n: &Notification,
) -> usize {
    let subs = match list(pool, user_id).await {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(user_id, error = ?e, "push: load subscriptions failed");
            return 0;
        }
    };
    let mut sent = 0;
    for sub in subs {
        match sender.send(&sub, n).await {
            Ok(Delivery::Sent) => sent += 1,
            Ok(Delivery::Gone) => {
                let _ = sqlx::query("DELETE FROM push_subscriptions WHERE endpoint = $1")
                    .bind(&sub.endpoint)
                    .execute(pool)
                    .await;
            }
            Err(e) => tracing::warn!(user_id, error = %e, "push: send failed"),
        }
    }
    sent
}
