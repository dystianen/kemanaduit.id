//! Housekeeping: removes rows that can never be used again.

use sqlx::PgPool;

use crate::error::AppResult;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PruneStats {
    pub sessions: u64,
    pub magic_links: u64,
    pub tg_updates: u64,
    pub pending_prompts: u64,
}

impl PruneStats {
    pub fn total(&self) -> u64 {
        self.sessions + self.magic_links + self.tg_updates + self.pending_prompts
    }
}

/// Deletes expired sessions, magic links (and Telegram link codes) used or expired more than 7 days
/// ago, Telegram update ids older than 7 days, expired pending prompts, and archived deleted
/// transactions older than 30 days.
pub async fn prune(pool: &PgPool) -> AppResult<PruneStats> {
    let sessions = sqlx::query("DELETE FROM sessions WHERE expires_at < now()")
        .execute(pool)
        .await?
        .rows_affected();
    let magic_links = sqlx::query(
        "DELETE FROM magic_links \
         WHERE used_at < now() - interval '7 days' \
            OR expires_at < now() - interval '7 days'",
    )
    .execute(pool)
    .await?
    .rows_affected()
        + sqlx::query("DELETE FROM telegram_links WHERE expires_at < now() - interval '7 days'")
            .execute(pool)
            .await?
            .rows_affected();
    let tg_updates =
        sqlx::query("DELETE FROM tg_updates WHERE received_at < now() - interval '7 days'")
            .execute(pool)
            .await?
            .rows_affected();
    let pending_prompts = sqlx::query("DELETE FROM pending_prompts WHERE expires_at < now()")
        .execute(pool)
        .await?
        .rows_affected();
    sqlx::query("DELETE FROM receipt_scans WHERE created_at < now() - interval '2 days'")
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM deleted_transactions WHERE deleted_at < now() - interval '30 days'")
        .execute(pool)
        .await?;
    // Notification keys carry their date, so old ones never come back.
    sqlx::query("DELETE FROM notification_reads WHERE read_at < now() - interval '180 days'")
        .execute(pool)
        .await?;
    Ok(PruneStats {
        sessions,
        magic_links,
        tg_updates,
        pending_prompts,
    })
}
