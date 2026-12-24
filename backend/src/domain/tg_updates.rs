use sqlx::PgPool;

use crate::error::AppResult;

/// Records a Telegram `update_id`; returns false when it was already seen.
pub async fn claim(pool: &PgPool, update_id: i64) -> AppResult<bool> {
    let inserted =
        sqlx::query("INSERT INTO tg_updates (update_id) VALUES ($1) ON CONFLICT DO NOTHING")
            .bind(update_id)
            .execute(pool)
            .await?
            .rows_affected();
    Ok(inserted > 0)
}
