use chrono_tz::Tz;
use sqlx::{FromRow, PgConnection, PgPool};

use super::seed;
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct User {
    pub id: i64,
    pub display_name: String,
    pub telegram_id: Option<i64>,
    pub telegram_username: Option<String>,
    pub timezone: String,
    pub period_start_day: i16,
    pub active_group_id: i64,
}

#[derive(Debug, Clone)]
pub struct TelegramIdentity {
    pub id: i64,
    pub first_name: String,
    pub last_name: Option<String>,
    pub username: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct ProfilePatch {
    pub display_name: Option<String>,
    pub timezone: Option<String>,
    pub period_start_day: Option<i16>,
}

#[derive(FromRow)]
struct UserRow {
    id: i64,
    display_name: String,
    telegram_id: Option<i64>,
    telegram_username: Option<String>,
    timezone: String,
    period_start_day: i16,
    active_group_id: Option<i64>,
}

impl TryFrom<UserRow> for User {
    type Error = AppError;

    fn try_from(r: UserRow) -> AppResult<User> {
        let active_group_id = r.active_group_id.ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("user {} has no active group", r.id))
        })?;
        Ok(User {
            id: r.id,
            display_name: r.display_name,
            telegram_id: r.telegram_id,
            telegram_username: r.telegram_username,
            timezone: r.timezone,
            period_start_day: r.period_start_day,
            active_group_id,
        })
    }
}

const USER_COLS: &str = "id, display_name, telegram_id, telegram_username, timezone, \
                         period_start_day, active_group_id";

async fn fetch_by_telegram(conn: &mut PgConnection, tg: i64) -> AppResult<Option<User>> {
    let row: Option<UserRow> = sqlx::query_as(&format!(
        "SELECT {USER_COLS} FROM users WHERE telegram_id = $1"
    ))
    .bind(tg)
    .fetch_optional(conn)
    .await?;
    row.map(User::try_from).transpose()
}

fn display_name_of(i: &TelegramIdentity) -> String {
    let full = match i.last_name.as_deref() {
        Some(l) if !l.trim().is_empty() => format!("{} {}", i.first_name, l),
        _ => i.first_name.clone(),
    };
    full.trim().chars().take(64).collect()
}

/// Mencari user berdasarkan Telegram id; kalau belum ada, dibuat bersama grup
/// Personal (owner, seed, grup aktif) dalam satu transaksi.
/// Mengembalikan `(user, created)`.
pub async fn upsert_from_telegram(
    pool: &PgPool,
    identity: &TelegramIdentity,
) -> AppResult<(User, bool)> {
    let mut tx = pool.begin().await?;
    if fetch_by_telegram(&mut tx, identity.id).await?.is_some() {
        sqlx::query("UPDATE users SET telegram_username = $2 WHERE telegram_id = $1")
            .bind(identity.id)
            .bind(&identity.username)
            .execute(&mut *tx)
            .await?;
        let user = fetch_by_telegram(&mut tx, identity.id)
            .await?
            .ok_or(AppError::NotFound)?;
        tx.commit().await?;
        return Ok((user, false));
    }

    let user_id: Option<i64> = sqlx::query_scalar(
        "INSERT INTO users (display_name, telegram_id, telegram_username) \
         VALUES ($1, $2, $3) ON CONFLICT (telegram_id) DO NOTHING RETURNING id",
    )
    .bind(display_name_of(identity))
    .bind(identity.id)
    .bind(&identity.username)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(user_id) = user_id else {
        // Request paralel sudah membuat user ini; pakai hasilnya.
        let user = fetch_by_telegram(&mut tx, identity.id)
            .await?
            .ok_or(AppError::NotFound)?;
        tx.commit().await?;
        return Ok((user, false));
    };

    let group_id: i64 = sqlx::query_scalar(
        "INSERT INTO groups (name, is_personal, owner_id) VALUES ('Personal', true, $1) \
         RETURNING id",
    )
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'owner')")
        .bind(group_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    seed::seed_group(&mut tx, group_id).await?;
    sqlx::query("UPDATE users SET active_group_id = $2 WHERE id = $1")
        .bind(user_id)
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    let user = fetch_by_telegram(&mut tx, identity.id)
        .await?
        .ok_or(AppError::NotFound)?;
    tx.commit().await?;
    Ok((user, true))
}

pub async fn get(pool: &PgPool, id: i64) -> AppResult<User> {
    let row: UserRow = sqlx::query_as(&format!("SELECT {USER_COLS} FROM users WHERE id = $1"))
        .bind(id)
        .fetch_one(pool)
        .await?;
    row.try_into()
}

pub async fn find_by_telegram_id(pool: &PgPool, tg_id: i64) -> AppResult<Option<User>> {
    let mut conn = pool.acquire().await?;
    fetch_by_telegram(&mut conn, tg_id).await
}

pub async fn update_profile(pool: &PgPool, id: i64, patch: ProfilePatch) -> AppResult<User> {
    let name = patch.display_name.map(|n| n.trim().to_string());
    if let Some(n) = &name {
        if n.is_empty() || n.chars().count() > 64 {
            return Err(AppError::Validation(
                "Nama harus 1 sampai 64 karakter.".into(),
            ));
        }
    }
    if let Some(tz) = &patch.timezone {
        if tz.parse::<Tz>().is_err() {
            return Err(AppError::Validation("Zona waktu tidak dikenal.".into()));
        }
    }
    if let Some(d) = patch.period_start_day {
        if !(1..=28).contains(&d) {
            return Err(AppError::Validation(
                "Tanggal mulai periode harus antara 1 sampai 28.".into(),
            ));
        }
    }
    let row: UserRow = sqlx::query_as(&format!(
        "UPDATE users SET display_name = COALESCE($2, display_name), \
         timezone = COALESCE($3, timezone), \
         period_start_day = COALESCE($4, period_start_day) \
         WHERE id = $1 RETURNING {USER_COLS}"
    ))
    .bind(id)
    .bind(name)
    .bind(patch.timezone)
    .bind(patch.period_start_day)
    .fetch_one(pool)
    .await?;
    row.try_into()
}

/// Mengganti grup aktif; NotFound kalau `user_id` bukan anggota `group_id`.
pub async fn set_active_group(pool: &PgPool, user_id: i64, group_id: i64) -> AppResult<()> {
    let res = sqlx::query(
        "UPDATE users SET active_group_id = $2 WHERE id = $1 AND EXISTS \
         (SELECT 1 FROM group_members WHERE group_id = $2 AND user_id = $1)",
    )
    .bind(user_id)
    .bind(group_id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}
