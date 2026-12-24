use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgPool};

use super::seed;
use super::types::Role;
use super::users::decrypt_err;
use crate::{
    crypto::Crypto,
    error::{AppError, AppResult},
    i18n::Msg,
};

#[derive(Debug, Clone, Serialize)]
pub struct GroupSummary {
    pub id: i64,
    pub name: String,
    pub is_personal: bool,
    pub role: Role,
    pub member_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Member {
    pub user_id: i64,
    pub display_name: String,
    pub telegram_username: Option<String>,
    pub role: Role,
    pub joined_at: DateTime<Utc>,
}

fn parse_role(s: &str) -> AppResult<Role> {
    s.parse::<Role>()
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))
}

#[derive(FromRow)]
struct SummaryRow {
    id: i64,
    name: String,
    is_personal: bool,
    role: String,
    member_count: i64,
}

impl SummaryRow {
    fn into_summary(self) -> AppResult<GroupSummary> {
        Ok(GroupSummary {
            id: self.id,
            name: self.name,
            is_personal: self.is_personal,
            role: parse_role(&self.role)?,
            member_count: self.member_count,
        })
    }
}

#[derive(FromRow)]
struct MemberRow {
    id: i64,
    display_name_enc: Vec<u8>,
    telegram_username_enc: Option<Vec<u8>>,
    role: String,
    joined_at: DateTime<Utc>,
}

const SUMMARY_SELECT: &str = "SELECT g.id, g.name, g.is_personal, gm.role, \
     (SELECT count(*) FROM group_members m WHERE m.group_id = g.id) AS member_count \
     FROM groups g JOIN group_members gm ON gm.group_id = g.id";

/// Role `user_id` di grup; NotFound kalau bukan anggota.
pub async fn require_member(pool: &PgPool, group_id: i64, user_id: i64) -> AppResult<Role> {
    let role: Option<String> =
        sqlx::query_scalar("SELECT role FROM group_members WHERE group_id = $1 AND user_id = $2")
            .bind(group_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    parse_role(&role.ok_or(AppError::NotFound)?)
}

/// Whether the group is a Personal group (single member). NotFound if missing.
pub async fn is_personal(pool: &PgPool, group_id: i64) -> AppResult<bool> {
    Ok(
        sqlx::query_scalar("SELECT is_personal FROM groups WHERE id = $1")
            .bind(group_id)
            .fetch_one(pool)
            .await?,
    )
}

/// NotFound kalau bukan anggota, Forbidden kalau hanya member.
pub async fn require_owner(pool: &PgPool, group_id: i64, user_id: i64) -> AppResult<()> {
    match require_member(pool, group_id, user_id).await? {
        Role::Owner => Ok(()),
        Role::Member => Err(AppError::Forbidden),
    }
}

/// Grup Personal di urutan pertama, sisanya urut nama.
pub async fn list_for_user(pool: &PgPool, user_id: i64) -> AppResult<Vec<GroupSummary>> {
    let rows: Vec<SummaryRow> = sqlx::query_as(&format!(
        "{SUMMARY_SELECT} WHERE gm.user_id = $1 ORDER BY g.is_personal DESC, g.name, g.id"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(SummaryRow::into_summary).collect()
}

fn validate_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(AppError::Validation(Msg::GroupNameLength));
    }
    Ok(name.to_string())
}

pub(crate) async fn summary_for(
    conn: &mut PgConnection,
    group_id: i64,
    user_id: i64,
) -> AppResult<GroupSummary> {
    let row: SummaryRow = sqlx::query_as(&format!(
        "{SUMMARY_SELECT} WHERE g.id = $1 AND gm.user_id = $2"
    ))
    .bind(group_id)
    .bind(user_id)
    .fetch_one(conn)
    .await?;
    row.into_summary()
}

/// Membuat grup bersama (bukan Personal) dengan `owner_id` sebagai owner, lengkap dengan seed.
pub async fn create_shared(pool: &PgPool, owner_id: i64, name: &str) -> AppResult<GroupSummary> {
    let name = validate_name(name)?;
    let mut tx = pool.begin().await?;
    let group_id: i64 = sqlx::query_scalar(
        "INSERT INTO groups (name, is_personal, owner_id) VALUES ($1, false, $2) RETURNING id",
    )
    .bind(&name)
    .bind(owner_id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'owner')")
        .bind(group_id)
        .bind(owner_id)
        .execute(&mut *tx)
        .await?;
    let owner_lang: String = sqlx::query_scalar("SELECT language FROM users WHERE id = $1")
        .bind(owner_id)
        .fetch_one(&mut *tx)
        .await?;
    seed::seed_group(&mut tx, group_id, owner_lang.parse().unwrap_or_default()).await?;
    let summary = summary_for(&mut tx, group_id, owner_id).await?;
    tx.commit().await?;
    Ok(summary)
}

/// Mengganti nama grup. Otorisasi (owner) dicek pemanggil lewat `require_owner`;
/// ringkasan dikembalikan dari sudut pandang owner grup.
pub async fn rename(pool: &PgPool, group_id: i64, name: &str) -> AppResult<GroupSummary> {
    let name = validate_name(name)?;
    let mut tx = pool.begin().await?;
    let owner_id: i64 =
        sqlx::query_scalar("UPDATE groups SET name = $2 WHERE id = $1 RETURNING owner_id")
            .bind(group_id)
            .bind(&name)
            .fetch_one(&mut *tx)
            .await?;
    let summary = summary_for(&mut tx, group_id, owner_id).await?;
    tx.commit().await?;
    Ok(summary)
}

/// Owner dulu, lalu urut waktu bergabung (tidak bergantung pada nama, jadi
/// urutan tetap bisa dikerjakan DB walau nama terenkripsi).
pub async fn list_members(pool: &PgPool, crypto: &Crypto, group_id: i64) -> AppResult<Vec<Member>> {
    let rows: Vec<MemberRow> = sqlx::query_as(
        "SELECT u.id, u.display_name_enc, u.telegram_username_enc, gm.role, gm.joined_at \
         FROM group_members gm JOIN users u ON u.id = gm.user_id \
         WHERE gm.group_id = $1 ORDER BY (gm.role = 'owner') DESC, gm.joined_at, u.id",
    )
    .bind(group_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(Member {
                user_id: r.id,
                display_name: crypto.decrypt(&r.display_name_enc).map_err(decrypt_err)?,
                telegram_username: crypto
                    .decrypt_opt(r.telegram_username_enc.as_deref())
                    .map_err(decrypt_err)?,
                role: parse_role(&r.role)?,
                joined_at: r.joined_at,
            })
        })
        .collect()
}

/// Owner boleh mengeluarkan siapa pun kecuali dirinya; member hanya boleh keluar sendiri.
/// Grup aktif target dikembalikan ke grup Personal kalau grup ini yang aktif.
pub async fn remove_member(
    pool: &PgPool,
    group_id: i64,
    actor_id: i64,
    target_id: i64,
) -> AppResult<()> {
    let actor_role = require_member(pool, group_id, actor_id).await?;
    if actor_id == target_id {
        if actor_role == Role::Owner {
            return Err(AppError::Validation(Msg::OwnerCannotLeave));
        }
    } else {
        if actor_role != Role::Owner {
            return Err(AppError::Forbidden);
        }
        require_member(pool, group_id, target_id).await?;
    }

    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM group_members WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(target_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE users SET active_group_id = (SELECT id FROM groups \
         WHERE owner_id = $1 AND is_personal LIMIT 1) \
         WHERE id = $1 AND active_group_id = $2",
    )
    .bind(target_id)
    .bind(group_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Deletes a shared group and everything in it in one transaction. Only the
/// owner may do it (member: Forbidden, non-member: NotFound) and never the
/// Personal group. Members whose active group is this one fall back to their own
/// Personal group first, so `ON DELETE SET NULL` never leaves them without one.
pub async fn delete(pool: &PgPool, group_id: i64, actor_id: i64) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let is_personal: bool =
        sqlx::query_scalar("SELECT is_personal FROM groups WHERE id = $1 FOR UPDATE")
            .bind(group_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::NotFound)?;
    let role: Option<String> =
        sqlx::query_scalar("SELECT role FROM group_members WHERE group_id = $1 AND user_id = $2")
            .bind(group_id)
            .bind(actor_id)
            .fetch_optional(&mut *tx)
            .await?;
    match parse_role(&role.ok_or(AppError::NotFound)?)? {
        Role::Owner => {}
        Role::Member => return Err(AppError::Forbidden),
    }
    if is_personal {
        return Err(AppError::Validation(Msg::PersonalGroupUndeletable));
    }

    sqlx::query(
        "UPDATE users u SET active_group_id = (SELECT p.id FROM groups p \
         WHERE p.owner_id = u.id AND p.is_personal LIMIT 1) \
         WHERE u.active_group_id = $1",
    )
    .bind(group_id)
    .execute(&mut *tx)
    .await?;
    // Transactions reference wallets without a cascade: remove them first.
    // Everything else (wallets, categories, invites, members, pending prompts)
    // goes with the group via ON DELETE CASCADE; there is no budgets table.
    sqlx::query("DELETE FROM transactions WHERE group_id = $1")
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM groups WHERE id = $1")
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
