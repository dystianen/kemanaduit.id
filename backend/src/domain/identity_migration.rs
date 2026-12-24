//! One-time move of account identity from plaintext columns to the encrypted
//! `_enc` / `_idx` columns added by migration 0004, then drops the plaintext.
//! Idempotent: once the plaintext columns are gone it does nothing.

use sqlx::{FromRow, PgConnection, PgPool};

use crate::crypto::Crypto;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MigrationStats {
    /// False when the plaintext columns were already gone (no-op run).
    pub ran: bool,
    /// `VACUUM FULL` rewrote the tables so dropped plaintext leaves the heap.
    pub vacuumed: bool,
    pub users: u64,
    pub invites: u64,
}

async fn column_exists(conn: &mut PgConnection, table: &str, column: &str) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = $1 AND column_name = $2)",
    )
    .bind(table)
    .bind(column)
    .fetch_one(conn)
    .await
}

#[derive(FromRow)]
struct PlainUser {
    id: i64,
    display_name: Option<String>,
    telegram_username: Option<String>,
    telegram_id: Option<i64>,
}

#[derive(FromRow)]
struct PlainInvite {
    token: String,
    label: Option<String>,
}

pub async fn run(pool: &PgPool, crypto: &Crypto) -> anyhow::Result<MigrationStats> {
    let mut tx = pool.begin().await?;
    // Cheap check first so a migrated DB is never locked on startup.
    let users_plain = column_exists(&mut tx, "users", "display_name").await?;
    let invites_plain = column_exists(&mut tx, "group_invites", "label").await?;
    if !users_plain && !invites_plain {
        return Ok(MigrationStats::default());
    }
    // Do not hang startup forever behind a long-running transaction.
    sqlx::query("SET LOCAL lock_timeout = '30s'")
        .execute(&mut *tx)
        .await?;
    // Block concurrent writers (e.g. an old binary still running) and other
    // migrators, then re-check under the lock.
    sqlx::query("LOCK TABLE users, group_invites IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    let users_plain = column_exists(&mut tx, "users", "display_name").await?;
    let invites_plain = column_exists(&mut tx, "group_invites", "label").await?;
    let mut stats = MigrationStats {
        ran: users_plain || invites_plain,
        ..Default::default()
    };

    if users_plain {
        let rows: Vec<PlainUser> = sqlx::query_as(
            "SELECT id, display_name, telegram_username, telegram_id FROM users ORDER BY id",
        )
        .fetch_all(&mut *tx)
        .await?;
        for r in rows {
            let tg = r.telegram_id.map(|id| id.to_string());
            sqlx::query(
                "UPDATE users SET \
                 display_name_enc = COALESCE($2, display_name_enc), \
                 telegram_username_enc = COALESCE($3, telegram_username_enc), \
                 telegram_id_enc = COALESCE($4, telegram_id_enc), \
                 telegram_id_idx = COALESCE($5, telegram_id_idx) \
                 WHERE id = $1",
            )
            .bind(r.id)
            .bind(r.display_name.as_deref().map(|n| crypto.encrypt(n)))
            .bind(r.telegram_username.as_deref().map(|u| crypto.encrypt(u)))
            .bind(tg.as_deref().map(|t| crypto.encrypt(t)))
            .bind(tg.as_deref().map(|t| crypto.blind_index("telegram_id", t)))
            .execute(&mut *tx)
            .await?;
            stats.users += 1;
        }
        sqlx::query(
            "ALTER TABLE users DROP CONSTRAINT IF EXISTS users_telegram_id_key, \
             DROP COLUMN display_name, DROP COLUMN telegram_username, DROP COLUMN telegram_id",
        )
        .execute(&mut *tx)
        .await?;
        // Fails (and rolls everything back) if some row had no name at all.
        sqlx::query("ALTER TABLE users ALTER COLUMN display_name_enc SET NOT NULL")
            .execute(&mut *tx)
            .await?;
    }

    if invites_plain {
        let rows: Vec<PlainInvite> =
            sqlx::query_as("SELECT token, label FROM group_invites WHERE label IS NOT NULL")
                .fetch_all(&mut *tx)
                .await?;
        for r in rows {
            sqlx::query("UPDATE group_invites SET label_enc = $2 WHERE token = $1")
                .bind(&r.token)
                .bind(r.label.as_deref().map(|l| crypto.encrypt(l)))
                .execute(&mut *tx)
                .await?;
            stats.invites += 1;
        }
        sqlx::query("ALTER TABLE group_invites DROP COLUMN label")
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    if stats.ran {
        // Dropped columns stay in the heap until the table is rewritten; the
        // nulled raw_text (migration 0003) too. Must run outside a transaction.
        sqlx::raw_sql("VACUUM FULL users, group_invites, transactions")
            .execute(pool)
            .await?;
        stats.vacuumed = true;
    }
    Ok(stats)
}
