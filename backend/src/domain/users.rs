use chrono_tz::Tz;
use sqlx::{FromRow, PgConnection, PgPool};

use super::seed;
use crate::{
    crypto::{Crypto, CryptoError},
    error::{AppError, AppResult},
    i18n::{Lang, Msg},
};

#[derive(Debug, Clone)]
pub struct User {
    pub id: i64,
    pub display_name: String,
    pub telegram_id: Option<i64>,
    pub telegram_username: Option<String>,
    pub timezone: String,
    /// True: the web app follows the device's timezone; false: the user picked one.
    pub timezone_auto: bool,
    pub period_start_day: i16,
    pub active_group_id: i64,
    pub language: Lang,
    pub reminder_enabled: bool,
    /// Local hour (0..=23) of the daily reminder.
    pub reminder_hour: i16,
    pub weekly_summary: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TelegramIdentity {
    pub id: i64,
    pub first_name: String,
    pub last_name: Option<String>,
    pub username: Option<String>,
    /// Telegram `language_code` (or the browser language on web sign-in).
    /// Only used when the account is created; see [`Lang::from_tag`].
    pub language_code: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct ProfilePatch {
    pub display_name: Option<String>,
    pub timezone: Option<String>,
    pub timezone_auto: Option<bool>,
    pub period_start_day: Option<i16>,
    pub language: Option<Lang>,
    pub reminder_enabled: Option<bool>,
    pub reminder_hour: Option<i16>,
    pub weekly_summary: Option<bool>,
}

#[derive(FromRow)]
struct UserRow {
    id: i64,
    display_name_enc: Vec<u8>,
    telegram_id_enc: Option<Vec<u8>>,
    telegram_username_enc: Option<Vec<u8>>,
    timezone: String,
    timezone_auto: bool,
    period_start_day: i16,
    active_group_id: Option<i64>,
    language: String,
    reminder_enabled: bool,
    reminder_hour: i16,
    weekly_summary: bool,
}

pub(crate) fn decrypt_err(e: CryptoError) -> AppError {
    AppError::Internal(anyhow::anyhow!(e))
}

impl UserRow {
    fn into_user(self, crypto: &Crypto) -> AppResult<User> {
        let active_group_id = self.active_group_id.ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("user {} has no active group", self.id))
        })?;
        let telegram_id = crypto
            .decrypt_opt(self.telegram_id_enc.as_deref())
            .map_err(decrypt_err)?
            .map(|s| {
                s.parse::<i64>().map_err(|_| {
                    AppError::Internal(anyhow::anyhow!(
                        "user {} has a malformed telegram id",
                        self.id
                    ))
                })
            })
            .transpose()?;
        Ok(User {
            id: self.id,
            display_name: crypto
                .decrypt(&self.display_name_enc)
                .map_err(decrypt_err)?,
            telegram_id,
            telegram_username: crypto
                .decrypt_opt(self.telegram_username_enc.as_deref())
                .map_err(decrypt_err)?,
            timezone: self.timezone,
            timezone_auto: self.timezone_auto,
            period_start_day: self.period_start_day,
            active_group_id,
            language: self.language.parse().unwrap_or_default(),
            reminder_enabled: self.reminder_enabled,
            reminder_hour: self.reminder_hour,
            weekly_summary: self.weekly_summary,
        })
    }
}

const USER_COLS: &str = "id, display_name_enc, telegram_id_enc, telegram_username_enc, timezone, \
                         timezone_auto, period_start_day, active_group_id, language, reminder_enabled, \
                         reminder_hour, weekly_summary";

const TELEGRAM_ID_DOMAIN: &str = "telegram_id";

fn telegram_idx(crypto: &Crypto, tg: i64) -> Vec<u8> {
    crypto.blind_index(TELEGRAM_ID_DOMAIN, &tg.to_string())
}

async fn fetch_by_telegram(
    conn: &mut PgConnection,
    crypto: &Crypto,
    tg: i64,
) -> AppResult<Option<User>> {
    let row: Option<UserRow> = sqlx::query_as(&format!(
        "SELECT {USER_COLS} FROM users WHERE telegram_id_idx = $1"
    ))
    .bind(telegram_idx(crypto, tg))
    .fetch_optional(conn)
    .await?;
    row.map(|r| r.into_user(crypto)).transpose()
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
/// Nama tampilan yang sudah ada tidak ditimpa; hanya username Telegram yang
/// diperbarui (kalau berubah).
pub async fn upsert_from_telegram(
    pool: &PgPool,
    crypto: &Crypto,
    identity: &TelegramIdentity,
) -> AppResult<(User, bool)> {
    let idx = telegram_idx(crypto, identity.id);
    let mut tx = pool.begin().await?;
    if let Some(mut user) = fetch_by_telegram(&mut tx, crypto, identity.id).await? {
        if user.telegram_username != identity.username {
            sqlx::query("UPDATE users SET telegram_username_enc = $2 WHERE telegram_id_idx = $1")
                .bind(&idx)
                .bind(identity.username.as_deref().map(|u| crypto.encrypt(u)))
                .execute(&mut *tx)
                .await?;
            user.telegram_username = identity.username.clone();
        }
        tx.commit().await?;
        return Ok((user, false));
    }

    let user_id: Option<i64> = sqlx::query_scalar(
        "INSERT INTO users (display_name_enc, telegram_id_enc, telegram_id_idx, \
         telegram_username_enc, language) VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (telegram_id_idx) DO NOTHING RETURNING id",
    )
    .bind(crypto.encrypt(&display_name_of(identity)))
    .bind(crypto.encrypt(&identity.id.to_string()))
    .bind(&idx)
    .bind(identity.username.as_deref().map(|u| crypto.encrypt(u)))
    .bind(Lang::from_tag(identity.language_code.as_deref()).as_str())
    .fetch_optional(&mut *tx)
    .await?;
    let Some(user_id) = user_id else {
        // Request paralel sudah membuat user ini; pakai hasilnya.
        let user = fetch_by_telegram(&mut tx, crypto, identity.id)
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
    seed::seed_group(
        &mut tx,
        group_id,
        Lang::from_tag(identity.language_code.as_deref()),
    )
    .await?;
    sqlx::query("UPDATE users SET active_group_id = $2 WHERE id = $1")
        .bind(user_id)
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    let user = fetch_by_telegram(&mut tx, crypto, identity.id)
        .await?
        .ok_or(AppError::NotFound)?;
    tx.commit().await?;
    Ok((user, true))
}

pub async fn get(pool: &PgPool, crypto: &Crypto, id: i64) -> AppResult<User> {
    let row: UserRow = sqlx::query_as(&format!("SELECT {USER_COLS} FROM users WHERE id = $1"))
        .bind(id)
        .fetch_one(pool)
        .await?;
    row.into_user(crypto)
}

pub async fn find_by_telegram_id(
    pool: &PgPool,
    crypto: &Crypto,
    tg_id: i64,
) -> AppResult<Option<User>> {
    let mut conn = pool.acquire().await?;
    fetch_by_telegram(&mut conn, crypto, tg_id).await
}

pub async fn update_profile(
    pool: &PgPool,
    crypto: &Crypto,
    id: i64,
    patch: ProfilePatch,
) -> AppResult<User> {
    let name = patch.display_name.map(|n| n.trim().to_string());
    if let Some(n) = &name {
        if n.is_empty() || n.chars().count() > 64 {
            return Err(AppError::Validation(Msg::DisplayNameLength));
        }
    }
    if let Some(tz) = &patch.timezone {
        if tz.parse::<Tz>().is_err() {
            return Err(AppError::Validation(Msg::UnknownTimezone));
        }
    }
    if let Some(d) = patch.period_start_day {
        if !(1..=31).contains(&d) {
            return Err(AppError::Validation(Msg::PeriodStartDay));
        }
    }
    if let Some(h) = patch.reminder_hour {
        if !(0..=23).contains(&h) {
            return Err(AppError::Validation(Msg::ReminderHour));
        }
    }
    let row: UserRow = sqlx::query_as(&format!(
        "UPDATE users SET display_name_enc = COALESCE($2, display_name_enc), \
         timezone = COALESCE($3, timezone), \
         period_start_day = COALESCE($4, period_start_day), \
         language = COALESCE($5, language), \
         reminder_enabled = COALESCE($6, reminder_enabled), \
         reminder_hour = COALESCE($7, reminder_hour), \
         weekly_summary = COALESCE($8, weekly_summary), \
         timezone_auto = COALESCE($9, timezone_auto) \
         WHERE id = $1 RETURNING {USER_COLS}"
    ))
    .bind(id)
    .bind(name.as_deref().map(|n| crypto.encrypt(n)))
    .bind(patch.timezone)
    .bind(patch.period_start_day)
    .bind(patch.language.map(|l| l.as_str()))
    .bind(patch.reminder_enabled)
    .bind(patch.reminder_hour)
    .bind(patch.weekly_summary)
    .bind(patch.timezone_auto)
    .fetch_one(pool)
    .await?;
    row.into_user(crypto)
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
