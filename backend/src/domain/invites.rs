use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use super::{
    groups::{self, GroupSummary},
    users::decrypt_err,
};
use crate::{
    config::Config,
    crypto::Crypto,
    error::{AppError, AppResult},
    util,
};

#[derive(Debug, Clone, Serialize)]
pub struct Invite {
    pub token: String,
    pub url: String,
    pub label: Option<String>,
    pub expires_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct InviteRow {
    token: String,
    label_enc: Option<Vec<u8>>,
    expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InviteStatus {
    Valid,
    Expired,
    Used,
    Revoked,
}

#[derive(Debug, Clone, Serialize)]
pub struct InvitePreview {
    pub group_name: String,
    pub inviter_name: String,
    pub status: InviteStatus,
}

fn invite_url(cfg: &Config, token: &str) -> String {
    format!(
        "{}/undangan/{}",
        cfg.public_url.trim_end_matches('/'),
        token
    )
}

impl InviteRow {
    fn into_invite(self, cfg: &Config, crypto: &Crypto) -> AppResult<Invite> {
        Ok(Invite {
            url: invite_url(cfg, &self.token),
            label: crypto
                .decrypt_opt(self.label_enc.as_deref())
                .map_err(decrypt_err)?,
            token: self.token,
            expires_at: self.expires_at,
        })
    }
}

/// Hanya owner; grup Personal tidak bisa mengundang. Berlaku 24 jam.
pub async fn create(
    pool: &PgPool,
    crypto: &Crypto,
    cfg: &Config,
    group_id: i64,
    actor_id: i64,
    label: Option<&str>,
) -> AppResult<Invite> {
    groups::require_owner(pool, group_id, actor_id).await?;
    let is_personal: bool = sqlx::query_scalar("SELECT is_personal FROM groups WHERE id = $1")
        .bind(group_id)
        .fetch_one(pool)
        .await?;
    if is_personal {
        return Err(AppError::Validation(
            "Grup Personal tidak bisa mengundang anggota.".into(),
        ));
    }
    let label = label.map(str::trim).filter(|l| !l.is_empty());
    if label.is_some_and(|l| l.chars().count() > 100) {
        return Err(AppError::Validation(
            "Label undangan maksimal 100 karakter.".into(),
        ));
    }
    let row: InviteRow = sqlx::query_as(
        "INSERT INTO group_invites (token, group_id, created_by, label_enc, expires_at) \
         VALUES ($1, $2, $3, $4, now() + interval '24 hours') \
         RETURNING token, label_enc, expires_at",
    )
    .bind(util::random_token())
    .bind(group_id)
    .bind(actor_id)
    .bind(label.map(|l| crypto.encrypt(l)))
    .fetch_one(pool)
    .await?;
    row.into_invite(cfg, crypto)
}

/// Belum dipakai, belum dicabut, belum kedaluwarsa; terbaru dulu.
pub async fn list_active(
    pool: &PgPool,
    crypto: &Crypto,
    cfg: &Config,
    group_id: i64,
) -> AppResult<Vec<Invite>> {
    let rows: Vec<InviteRow> = sqlx::query_as(
        "SELECT token, label_enc, expires_at FROM group_invites \
         WHERE group_id = $1 AND used_by IS NULL AND revoked_at IS NULL AND expires_at > now() \
         ORDER BY expires_at DESC, token",
    )
    .bind(group_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| r.into_invite(cfg, crypto))
        .collect()
}

/// Token yang sudah dipakai/dicabut/tidak ada di grup ini → NotFound.
pub async fn revoke(pool: &PgPool, group_id: i64, token: &str) -> AppResult<()> {
    let res = sqlx::query(
        "UPDATE group_invites SET revoked_at = now() \
         WHERE token = $1 AND group_id = $2 AND used_by IS NULL AND revoked_at IS NULL",
    )
    .bind(token)
    .bind(group_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

#[derive(FromRow)]
struct PreviewRow {
    group_name: String,
    inviter_name_enc: Vec<u8>,
    revoked: bool,
    used: bool,
    expired: bool,
}

/// Prioritas status: revoked > used > expired > valid.
pub async fn preview(pool: &PgPool, crypto: &Crypto, token: &str) -> AppResult<InvitePreview> {
    let row: PreviewRow = sqlx::query_as(
        "SELECT g.name AS group_name, u.display_name_enc AS inviter_name_enc, \
                (i.revoked_at IS NOT NULL) AS revoked, (i.used_by IS NOT NULL) AS used, \
                (i.expires_at <= now()) AS expired \
         FROM group_invites i \
         JOIN groups g ON g.id = i.group_id \
         JOIN users u ON u.id = i.created_by \
         WHERE i.token = $1",
    )
    .bind(token)
    .fetch_one(pool)
    .await?;
    let status = if row.revoked {
        InviteStatus::Revoked
    } else if row.used {
        InviteStatus::Used
    } else if row.expired {
        InviteStatus::Expired
    } else {
        InviteStatus::Valid
    };
    Ok(InvitePreview {
        group_name: row.group_name,
        inviter_name: crypto.decrypt(&row.inviter_name_enc).map_err(decrypt_err)?,
        status,
    })
}

#[derive(FromRow)]
struct LockedInvite {
    group_id: i64,
    personal: bool,
    revoked: bool,
    used: bool,
    expired: bool,
}

/// Atomik: baris undangan dikunci `FOR UPDATE`, jadi dua penerima bersamaan tidak
/// bisa sama-sama memakai satu link.
pub async fn accept(pool: &PgPool, token: &str, user_id: i64) -> AppResult<GroupSummary> {
    let mut tx = pool.begin().await?;
    let inv: LockedInvite = sqlx::query_as(
        "SELECT i.group_id, g.is_personal AS personal, (i.revoked_at IS NOT NULL) AS revoked, \
                (i.used_by IS NOT NULL) AS used, (i.expires_at <= now()) AS expired \
         FROM group_invites i JOIN groups g ON g.id = i.group_id \
         WHERE i.token = $1 FOR UPDATE OF i",
    )
    .bind(token)
    .fetch_one(&mut *tx)
    .await?;
    if inv.personal || inv.revoked || inv.used || inv.expired {
        return Err(AppError::Validation(
            "Link undangan sudah tidak berlaku.".into(),
        ));
    }
    let is_member: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM group_members WHERE group_id = $1 AND user_id = $2)",
    )
    .bind(inv.group_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;
    if is_member {
        return Err(AppError::Validation(
            "Kamu sudah menjadi anggota grup ini.".into(),
        ));
    }
    let inserted = sqlx::query(
        "INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'member') \
         ON CONFLICT DO NOTHING",
    )
    .bind(inv.group_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if inserted.rows_affected() == 0 {
        // tx dropped without commit: the token stays unused.
        return Err(AppError::Validation(
            "Kamu sudah menjadi anggota grup ini.".into(),
        ));
    }
    sqlx::query("UPDATE group_invites SET used_by = $2, used_at = now() WHERE token = $1")
        .bind(token)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    // Inline (not users::set_active_group) so it commits atomically with the membership.
    sqlx::query("UPDATE users SET active_group_id = $2 WHERE id = $1")
        .bind(user_id)
        .bind(inv.group_id)
        .execute(&mut *tx)
        .await?;
    let summary = groups::summary_for(&mut tx, inv.group_id, user_id).await?;
    tx.commit().await?;
    Ok(summary)
}
