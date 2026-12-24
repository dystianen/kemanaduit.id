use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgConnection, PgPool};

use super::types::TxKind;
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
    parser::CategoryRef,
};

const MAX_KEYWORDS: usize = 30;
pub const MAX_NAME_CHARS: usize = 50;
pub const MAX_ICON_BYTES: usize = 16;
pub const MAX_KEYWORD_CHARS: usize = 40;

#[derive(Debug, Clone, Serialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: TxKind,
    pub icon: String,
    pub color: String,
    pub keywords: Vec<String>,
    /// Monthly budget (expense categories only); `None` = no budget.
    pub monthly_budget: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CategoryInput {
    pub name: String,
    pub kind: TxKind,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
}

#[derive(FromRow)]
struct CategoryRow {
    id: i64,
    name: String,
    kind: String,
    icon: String,
    color: String,
    keywords: Vec<String>,
    monthly_budget: Option<i64>,
}

impl CategoryRow {
    fn into_category(self) -> AppResult<Category> {
        Ok(Category {
            id: self.id,
            name: self.name,
            kind: self
                .kind
                .parse::<TxKind>()
                .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?,
            icon: self.icon,
            color: self.color,
            keywords: self.keywords,
            monthly_budget: self.monthly_budget,
        })
    }
}

const SELECT: &str = "SELECT id, name, kind, icon, color, keywords, monthly_budget FROM categories";

static COLOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#[0-9a-fA-F]{6}$").expect("static regex"));

fn normalize_keywords(raw: &[String]) -> AppResult<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for k in raw {
        let k = k.trim().to_lowercase();
        if k.chars().count() > MAX_KEYWORD_CHARS {
            return Err(AppError::Validation(Msg::KeywordTooLong));
        }
        if !k.is_empty() && !out.contains(&k) {
            out.push(k);
        }
    }
    Ok(out)
}

struct Clean {
    name: String,
    icon: Option<String>,
    color: Option<String>,
    keywords: Vec<String>,
}

fn clean(input: &CategoryInput) -> AppResult<Clean> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation(Msg::CategoryNameRequired));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::Validation(Msg::CategoryNameTooLong));
    }
    if let Some(color) = &input.color {
        if !COLOR_RE.is_match(color) {
            return Err(AppError::Validation(Msg::ColorFormat));
        }
    }
    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .map(str::to_string);
    if icon.as_ref().is_some_and(|i| i.len() > MAX_ICON_BYTES) {
        return Err(AppError::Validation(Msg::IconTooLong));
    }
    Ok(Clean {
        name,
        icon,
        color: input.color.clone(),
        keywords: normalize_keywords(&input.keywords)?,
    })
}

fn map_unique(e: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db) = &e {
        if db.code().as_deref() == Some("23505") && db.constraint() == Some("categories_name_uq") {
            return AppError::Validation(Msg::CategoryNameTaken);
        }
    }
    e.into()
}

/// Serialises keyword writes per group so two concurrent writes cannot both
/// claim the same keyword.
async fn lock_group(conn: &mut PgConnection, gid: i64) -> AppResult<()> {
    sqlx::query_scalar::<_, i64>("SELECT id FROM groups WHERE id = $1 FOR UPDATE")
        .bind(gid)
        .fetch_one(conn)
        .await?;
    Ok(())
}

/// `keywords` must already be normalized. `except` is the category being written.
async fn validate_keywords(
    conn: &mut PgConnection,
    gid: i64,
    except: Option<i64>,
    keywords: &[String],
) -> AppResult<()> {
    if keywords.len() > MAX_KEYWORDS {
        return Err(AppError::Validation(Msg::TooManyKeywords {
            max: MAX_KEYWORDS,
        }));
    }
    let others: Vec<(String, Vec<String>)> = sqlx::query_as(
        "SELECT name, keywords FROM categories WHERE group_id = $1 AND id <> $2 ORDER BY id",
    )
    .bind(gid)
    .bind(except.unwrap_or(-1))
    .fetch_all(conn)
    .await?;
    for kw in keywords {
        if let Some((name, _)) = others.iter().find(|(_, kws)| kws.contains(kw)) {
            return Err(AppError::Validation(Msg::KeywordInUse {
                keyword: kw.clone(),
                category: name.clone(),
            }));
        }
    }
    Ok(())
}

pub async fn list(pool: &PgPool, gid: i64) -> AppResult<Vec<Category>> {
    let rows: Vec<CategoryRow> = sqlx::query_as(&format!(
        "{SELECT} WHERE group_id = $1 ORDER BY (kind = 'income'), lower(name), id"
    ))
    .bind(gid)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(CategoryRow::into_category).collect()
}

pub(crate) async fn get_conn(conn: &mut PgConnection, gid: i64, id: i64) -> AppResult<Category> {
    let row: CategoryRow = sqlx::query_as(&format!("{SELECT} WHERE group_id = $1 AND id = $2"))
        .bind(gid)
        .bind(id)
        .fetch_one(conn)
        .await?;
    row.into_category()
}

pub async fn get(pool: &PgPool, gid: i64, id: i64) -> AppResult<Category> {
    let mut conn = pool.acquire().await?;
    get_conn(&mut conn, gid, id).await
}

pub async fn create(pool: &PgPool, gid: i64, input: CategoryInput) -> AppResult<Category> {
    let c = clean(&input)?;
    let mut tx = pool.begin().await?;
    lock_group(&mut tx, gid).await?;
    validate_keywords(&mut tx, gid, None, &c.keywords).await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO categories (group_id, name, kind, icon, color, keywords) \
         VALUES ($1, $2, $3, COALESCE($4, '📦'), COALESCE($5, '#94a3b8'), $6) RETURNING id",
    )
    .bind(gid)
    .bind(&c.name)
    .bind(input.kind.as_str())
    .bind(&c.icon)
    .bind(&c.color)
    .bind(&c.keywords)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_unique)?;
    let cat = get_conn(&mut tx, gid, id).await?;
    tx.commit().await?;
    Ok(cat)
}

pub async fn update(pool: &PgPool, gid: i64, id: i64, input: CategoryInput) -> AppResult<Category> {
    let c = clean(&input)?;
    let mut tx = pool.begin().await?;
    lock_group(&mut tx, gid).await?;
    // 404 for a missing / foreign category before any keyword message.
    let current = get_conn(&mut tx, gid, id).await?;
    if current.kind != input.kind {
        let used: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM transactions \
             WHERE category_id = $1 AND kind <> $2)",
        )
        .bind(id)
        .bind(input.kind.as_str())
        .fetch_one(&mut *tx)
        .await?;
        if used {
            return Err(AppError::Validation(Msg::CategoryKindLocked));
        }
    }
    validate_keywords(&mut tx, gid, Some(id), &c.keywords).await?;
    sqlx::query(
        "UPDATE categories SET name = $3, kind = $4, icon = COALESCE($5, icon), \
         color = COALESCE($6, color), keywords = $7, \
         monthly_budget = CASE WHEN $4 = 'expense' THEN monthly_budget END \
         WHERE group_id = $1 AND id = $2",
    )
    .bind(gid)
    .bind(id)
    .bind(&c.name)
    .bind(input.kind.as_str())
    .bind(&c.icon)
    .bind(&c.color)
    .bind(&c.keywords)
    .execute(&mut *tx)
    .await
    .map_err(map_unique)?;
    let cat = get_conn(&mut tx, gid, id).await?;
    tx.commit().await?;
    Ok(cat)
}

pub async fn delete(pool: &PgPool, gid: i64, id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM categories WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Used by the bot when it learns a keyword. No-op when the category already has it.
pub async fn add_keyword(
    pool: &PgPool,
    gid: i64,
    category_id: i64,
    keyword: &str,
) -> AppResult<()> {
    let kw = keyword.trim().to_lowercase();
    if kw.is_empty() {
        return Ok(());
    }
    if kw.chars().count() > MAX_KEYWORD_CHARS {
        return Err(AppError::Validation(Msg::KeywordTooLong));
    }
    let mut tx = pool.begin().await?;
    lock_group(&mut tx, gid).await?;
    let cat = get_conn(&mut tx, gid, category_id).await?;
    if cat.keywords.contains(&kw) {
        return Ok(());
    }
    let mut keywords = cat.keywords;
    keywords.push(kw);
    validate_keywords(&mut tx, gid, Some(category_id), &keywords).await?;
    sqlx::query("UPDATE categories SET keywords = $3 WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(category_id)
        .bind(&keywords)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn refs(pool: &PgPool, gid: i64) -> AppResult<Vec<CategoryRef>> {
    let rows: Vec<(i64, String, Vec<String>)> =
        sqlx::query_as("SELECT id, kind, keywords FROM categories WHERE group_id = $1 ORDER BY id")
            .bind(gid)
            .fetch_all(pool)
            .await?;
    rows.into_iter()
        .map(|(id, kind, keywords)| {
            Ok(CategoryRef {
                id,
                kind: kind
                    .parse::<TxKind>()
                    .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?,
                keywords,
            })
        })
        .collect()
}
