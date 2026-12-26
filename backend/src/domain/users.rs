use chrono_tz::Tz;
use sqlx::{FromRow, PgConnection, PgPool};

use super::name_privacy::{mask_email, mask_name};
use super::seed;
use super::types::NotifyVia;
use crate::google::GoogleIdentity;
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
    /// Email of the connected Google account, if any.
    pub google_email: Option<String>,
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
    /// Where reminders and budget alerts go when both Telegram and push are set up.
    pub notify_via: NotifyVia,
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

impl TelegramIdentity {
    /// What may be stored: the name masked (see [`name_privacy`]) and no
    /// username. The id stays; the bot needs it to reach the user.
    ///
    /// [`name_privacy`]: super::name_privacy
    pub fn private(&self) -> TelegramIdentity {
        TelegramIdentity {
            id: self.id,
            first_name: super::name_privacy::mask_name(&display_name_of(self)),
            last_name: None,
            username: None,
            language_code: self.language_code.clone(),
        }
    }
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
    pub notify_via: Option<NotifyVia>,
}

#[derive(FromRow)]
struct UserRow {
    id: i64,
    display_name_enc: Vec<u8>,
    telegram_id_enc: Option<Vec<u8>>,
    telegram_username_enc: Option<Vec<u8>>,
    google_email_enc: Option<Vec<u8>>,
    timezone: String,
    timezone_auto: bool,
    period_start_day: i16,
    active_group_id: Option<i64>,
    language: String,
    reminder_enabled: bool,
    reminder_hour: i16,
    weekly_summary: bool,
    notify_via: String,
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
            google_email: crypto
                .decrypt_opt(self.google_email_enc.as_deref())
                .map_err(decrypt_err)?,
            timezone: self.timezone,
            timezone_auto: self.timezone_auto,
            period_start_day: self.period_start_day,
            active_group_id,
            language: self.language.parse().unwrap_or_default(),
            reminder_enabled: self.reminder_enabled,
            reminder_hour: self.reminder_hour,
            weekly_summary: self.weekly_summary,
            notify_via: self.notify_via.parse().unwrap_or(NotifyVia::Telegram),
        })
    }
}

const USER_COLS: &str = "id, display_name_enc, telegram_id_enc, telegram_username_enc, \
                         google_email_enc, timezone, \
                         timezone_auto, period_start_day, active_group_id, language, reminder_enabled, \
                         reminder_hour, weekly_summary, notify_via";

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
    setup_new_user(&mut tx, user_id, identity.language_code.as_deref()).await?;
    let user = fetch_by_id(&mut tx, crypto, user_id).await?;
    tx.commit().await?;
    Ok((user, true))
}

/// Personal group (owner, seeded, active) for a user just inserted.
async fn setup_new_user(
    tx: &mut PgConnection,
    user_id: i64,
    language: Option<&str>,
) -> AppResult<()> {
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
    seed::seed_group(tx, group_id, Lang::from_tag(language)).await?;
    sqlx::query("UPDATE users SET active_group_id = $2 WHERE id = $1")
        .bind(user_id)
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn fetch_by_id(conn: &mut PgConnection, crypto: &Crypto, id: i64) -> AppResult<User> {
    let row: UserRow = sqlx::query_as(&format!("SELECT {USER_COLS} FROM users WHERE id = $1"))
        .bind(id)
        .fetch_one(conn)
        .await?;
    row.into_user(crypto)
}

const GOOGLE_SUB_DOMAIN: &str = "google_sub";

fn google_idx(crypto: &Crypto, sub: &str) -> Vec<u8> {
    crypto.blind_index(GOOGLE_SUB_DOMAIN, sub)
}

async fn id_by_google(
    conn: &mut PgConnection,
    crypto: &Crypto,
    sub: &str,
) -> AppResult<Option<i64>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM users WHERE google_sub_idx = $1")
            .bind(google_idx(crypto, sub))
            .fetch_optional(conn)
            .await?,
    )
}

/// Finds the user with this Google account, or creates one (with a Personal
/// group). The stored email follows the account. Returns `(user, created)`.
pub async fn upsert_from_google(
    pool: &PgPool,
    crypto: &Crypto,
    google: &GoogleIdentity,
    language: Option<&str>,
) -> AppResult<(User, bool)> {
    let mut tx = pool.begin().await?;
    if let Some(id) = id_by_google(&mut tx, crypto, &google.sub).await? {
        sqlx::query("UPDATE users SET google_email_enc = $2 WHERE id = $1")
            .bind(id)
            .bind(crypto.encrypt(&mask_email(&google.email)))
            .execute(&mut *tx)
            .await?;
        let user = fetch_by_id(&mut tx, crypto, id).await?;
        tx.commit().await?;
        return Ok((user, false));
    }
    let name = google
        .name
        .clone()
        .unwrap_or_else(|| google.email.split('@').next().unwrap_or("").to_string());
    let name: String = mask_name(name.trim()).chars().take(64).collect();
    let name = if name.is_empty() {
        "Kemanaduit".to_string()
    } else {
        name
    };
    let user_id: Option<i64> = sqlx::query_scalar(
        "INSERT INTO users (display_name_enc, google_sub_idx, google_email_enc, language) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (google_sub_idx) DO NOTHING RETURNING id",
    )
    .bind(crypto.encrypt(&name))
    .bind(google_idx(crypto, &google.sub))
    .bind(crypto.encrypt(&mask_email(&google.email)))
    .bind(Lang::from_tag(language).as_str())
    .fetch_optional(&mut *tx)
    .await?;
    let Some(user_id) = user_id else {
        // A parallel request created it first.
        let id = id_by_google(&mut tx, crypto, &google.sub)
            .await?
            .ok_or(AppError::NotFound)?;
        let user = fetch_by_id(&mut tx, crypto, id).await?;
        tx.commit().await?;
        return Ok((user, false));
    };
    setup_new_user(&mut tx, user_id, language).await?;
    let user = fetch_by_id(&mut tx, crypto, user_id).await?;
    tx.commit().await?;
    Ok((user, true))
}

/// True when the account has nothing worth keeping: no records of any kind
/// and no group besides its own Personal one. Such an account can be dropped
/// when its login is moved to another account.
async fn is_blank(conn: &mut PgConnection, user_id: i64) -> AppResult<bool> {
    let blank: bool = sqlx::query_scalar(
        "SELECT NOT EXISTS (SELECT 1 FROM transactions WHERE created_by = $1 OR updated_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM transfers WHERE created_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM debts WHERE created_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM debt_payments WHERE created_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM goals WHERE created_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM goal_entries WHERE created_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM recurring WHERE created_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM group_invites WHERE created_by = $1 OR used_by = $1) \
            AND NOT EXISTS (SELECT 1 FROM group_members m JOIN groups g ON g.id = m.group_id \
                            WHERE m.user_id = $1 AND NOT (g.is_personal AND g.owner_id = $1)) \
            AND NOT EXISTS (SELECT 1 FROM groups g WHERE g.owner_id = $1 AND NOT g.is_personal)",
    )
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await?;
    Ok(blank)
}

/// Deletes a blank account (see [`is_blank`]) with its Personal group.
async fn delete_blank(conn: &mut PgConnection, user_id: i64) -> AppResult<()> {
    sqlx::query("UPDATE users SET active_group_id = NULL WHERE id = $1")
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM groups WHERE owner_id = $1")
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Outcome of connecting a login to an account.
#[derive(Debug, Clone)]
pub enum Linked {
    /// Connected to the requested account.
    Done(User),
    /// The login already had an account with data and the requested account
    /// was blank, so the requested account was folded into it: the caller's
    /// web session is gone and they sign in again to land on `User`.
    Moved(User),
}

impl Linked {
    pub fn user(&self) -> &User {
        match self {
            Linked::Done(u) | Linked::Moved(u) => u,
        }
    }
}

/// Deletes the blank account `from` and gives its logins to `to` (which must
/// not already have a login of the same kind).
async fn fold_into(conn: &mut PgConnection, from: i64, to: i64) -> AppResult<()> {
    type Logins = (
        Option<Vec<u8>>,
        Option<Vec<u8>>,
        Option<Vec<u8>>,
        Option<Vec<u8>>,
        Option<Vec<u8>>,
    );
    let l: Logins = sqlx::query_as(
        "SELECT telegram_id_enc, telegram_id_idx, telegram_username_enc, google_sub_idx, \
         google_email_enc FROM users WHERE id = $1",
    )
    .bind(from)
    .fetch_one(&mut *conn)
    .await?;
    delete_blank(conn, from).await?;
    sqlx::query(
        "UPDATE users SET \
           telegram_id_enc = COALESCE(telegram_id_enc, $2), \
           telegram_id_idx = COALESCE(telegram_id_idx, $3), \
           telegram_username_enc = CASE WHEN telegram_id_idx IS NULL THEN $4 \
                                   ELSE telegram_username_enc END, \
           google_sub_idx = COALESCE(google_sub_idx, $5), \
           google_email_enc = CASE WHEN google_sub_idx IS NULL THEN $6 ELSE google_email_enc END \
         WHERE id = $1",
    )
    .bind(to)
    .bind(l.0)
    .bind(l.1)
    .bind(l.2)
    .bind(l.3)
    .bind(l.4)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Connects a Google account to `user_id`. If that Google account already has
/// another account, the blank one of the two gives way; if both hold data the
/// link is refused.
pub async fn link_google(
    pool: &PgPool,
    crypto: &Crypto,
    user_id: i64,
    google: &GoogleIdentity,
) -> AppResult<Linked> {
    let mut tx = pool.begin().await?;
    let me = fetch_by_id(&mut tx, crypto, user_id).await?;
    let owner = id_by_google(&mut tx, crypto, &google.sub).await?;
    if owner == Some(user_id) {
        tx.commit().await?;
        return Ok(Linked::Done(me));
    }
    if me.google_email.is_some() {
        return Err(AppError::Validation(Msg::GoogleAlreadyLinked));
    }
    if let Some(other) = owner {
        let other_user = fetch_by_id(&mut tx, crypto, other).await?;
        if is_blank(&mut tx, other).await? && other_user.telegram_id.is_none() {
            delete_blank(&mut tx, other).await?;
        } else if is_blank(&mut tx, user_id).await?
            && (me.telegram_id.is_none() || other_user.telegram_id.is_none())
        {
            fold_into(&mut tx, user_id, other).await?;
            let user = fetch_by_id(&mut tx, crypto, other).await?;
            tx.commit().await?;
            return Ok(Linked::Moved(user));
        } else {
            return Err(AppError::Validation(Msg::GoogleTaken));
        }
    }
    sqlx::query("UPDATE users SET google_sub_idx = $2, google_email_enc = $3 WHERE id = $1")
        .bind(user_id)
        .bind(google_idx(crypto, &google.sub))
        .bind(crypto.encrypt(&mask_email(&google.email)))
        .execute(&mut *tx)
        .await?;
    let user = fetch_by_id(&mut tx, crypto, user_id).await?;
    tx.commit().await?;
    Ok(Linked::Done(user))
}

/// Connects the Telegram account `identity` to `user_id` (after the user
/// opened a link code from the web). Same rule as [`link_google`]: when the
/// Telegram account already has an account, the blank one gives way.
pub async fn link_telegram(
    pool: &PgPool,
    crypto: &Crypto,
    user_id: i64,
    identity: &TelegramIdentity,
) -> AppResult<Linked> {
    let mut tx = pool.begin().await?;
    let me = fetch_by_id(&mut tx, crypto, user_id).await?;
    if me.telegram_id == Some(identity.id) {
        tx.commit().await?;
        return Ok(Linked::Done(me));
    }
    if me.telegram_id.is_some() {
        return Err(AppError::Validation(Msg::TelegramAlreadyLinked));
    }
    if let Some(other) = fetch_by_telegram(&mut tx, crypto, identity.id).await? {
        if is_blank(&mut tx, other.id).await? && other.google_email.is_none() {
            delete_blank(&mut tx, other.id).await?;
        } else if is_blank(&mut tx, user_id).await?
            && (me.google_email.is_none() || other.google_email.is_none())
        {
            fold_into(&mut tx, user_id, other.id).await?;
            let user = fetch_by_id(&mut tx, crypto, other.id).await?;
            tx.commit().await?;
            return Ok(Linked::Moved(user));
        } else {
            return Err(AppError::Validation(Msg::TelegramTaken));
        }
    }
    sqlx::query(
        "UPDATE users SET telegram_id_enc = $2, telegram_id_idx = $3, \
         telegram_username_enc = $4 WHERE id = $1",
    )
    .bind(user_id)
    .bind(crypto.encrypt(&identity.id.to_string()))
    .bind(telegram_idx(crypto, identity.id))
    .bind(identity.username.as_deref().map(|u| crypto.encrypt(u)))
    .execute(&mut *tx)
    .await?;
    let user = fetch_by_id(&mut tx, crypto, user_id).await?;
    tx.commit().await?;
    Ok(Linked::Done(user))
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
         display_name_custom = display_name_custom OR $2 IS NOT NULL, \
         timezone = COALESCE($3, timezone), \
         period_start_day = COALESCE($4, period_start_day), \
         language = COALESCE($5, language), \
         reminder_enabled = COALESCE($6, reminder_enabled), \
         reminder_hour = COALESCE($7, reminder_hour), \
         weekly_summary = COALESCE($8, weekly_summary), \
         timezone_auto = COALESCE($9, timezone_auto), \
         notify_via = COALESCE($10, notify_via) \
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
    .bind(patch.notify_via.map(|v| v.as_str()))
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

/// The user finished or skipped the first-run setup guide.
pub async fn is_onboarded(pool: &PgPool, user_id: i64) -> AppResult<bool> {
    Ok(
        sqlx::query_scalar("SELECT onboarded_at IS NOT NULL FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?
            .unwrap_or(true),
    )
}

/// Marks the setup guide as done (the first time only).
pub async fn mark_onboarded(pool: &PgPool, user_id: i64) -> AppResult<()> {
    sqlx::query("UPDATE users SET onboarded_at = COALESCE(onboarded_at, now()) WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}
