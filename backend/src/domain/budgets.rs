//! Monthly budgets per expense category and the alerts they trigger.

use chrono::NaiveDate;
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use super::{categories, transactions::MAX_AMOUNT, types::TxKind};
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
};

/// Alert thresholds in percent of the budget, ascending.
pub const THRESHOLDS: [i16; 2] = [80, 100];

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct BudgetStatus {
    pub category_id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub budget: i64,
    pub spent: i64,
}

/// A threshold that was just crossed for the first time in this period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetAlert {
    pub category_id: i64,
    pub name: String,
    pub icon: String,
    pub threshold: i16,
    pub budget: i64,
    pub spent: i64,
}

/// Sets (`Some`) or clears (`None`) the monthly budget of an expense category.
pub async fn set(
    pool: &PgPool,
    gid: i64,
    category_id: i64,
    amount: Option<i64>,
) -> AppResult<categories::Category> {
    if amount.is_some_and(|a| a <= 0 || a > MAX_AMOUNT) {
        return Err(AppError::Validation(Msg::BudgetAmount));
    }
    let cat = categories::get(pool, gid, category_id).await?;
    if amount.is_some() && cat.kind != TxKind::Expense {
        return Err(AppError::Validation(Msg::BudgetIncomeCategory));
    }
    sqlx::query("UPDATE categories SET monthly_budget = $3 WHERE group_id = $1 AND id = $2")
        .bind(gid)
        .bind(category_id)
        .bind(amount)
        .execute(pool)
        .await?;
    // A new budget starts with fresh alerts.
    sqlx::query("DELETE FROM budget_alerts WHERE category_id = $1")
        .bind(category_id)
        .execute(pool)
        .await?;
    categories::get(pool, gid, category_id).await
}

/// Spending against every budgeted category of the group in `[from, to]`,
/// fullest first.
pub async fn status(
    pool: &PgPool,
    gid: i64,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Vec<BudgetStatus>> {
    let rows = sqlx::query_as(
        "SELECT c.id AS category_id, c.name, c.icon, c.color, \
                c.monthly_budget AS budget, \
                COALESCE(SUM(t.amount), 0)::BIGINT AS spent \
         FROM categories c \
         LEFT JOIN transactions t ON t.category_id = c.id AND t.kind = 'expense' \
              AND t.occurred_on BETWEEN $2 AND $3 \
         WHERE c.group_id = $1 AND c.monthly_budget IS NOT NULL \
         GROUP BY c.id \
         ORDER BY (COALESCE(SUM(t.amount), 0)::float8 / c.monthly_budget) DESC, lower(c.name)",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Highest threshold `spent` has reached, if any.
pub fn reached(spent: i64, budget: i64) -> Option<i16> {
    if budget <= 0 {
        return None;
    }
    let pct = (spent as i128) * 100 / (budget as i128);
    THRESHOLDS
        .iter()
        .rev()
        .copied()
        .find(|t| pct >= i128::from(*t))
}

/// Checks one category after new spending and returns an alert when a
/// threshold is crossed for the first time in the period starting at `from`.
/// Lower thresholds crossed at the same time are marked as sent too.
pub async fn check(
    pool: &PgPool,
    gid: i64,
    category_id: i64,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Option<BudgetAlert>> {
    let row: Option<BudgetStatus> = sqlx::query_as(
        "SELECT c.id AS category_id, c.name, c.icon, c.color, \
                c.monthly_budget AS budget, \
                COALESCE((SELECT SUM(t.amount) FROM transactions t \
                  WHERE t.category_id = c.id AND t.kind = 'expense' \
                    AND t.occurred_on BETWEEN $3 AND $4), 0)::BIGINT AS spent \
         FROM categories c \
         WHERE c.group_id = $1 AND c.id = $2 AND c.monthly_budget IS NOT NULL",
    )
    .bind(gid)
    .bind(category_id)
    .bind(from)
    .bind(to)
    .fetch_optional(pool)
    .await?;
    let Some(s) = row else {
        return Ok(None);
    };
    let Some(top) = reached(s.spent, s.budget) else {
        return Ok(None);
    };
    let mut alert = None;
    for t in THRESHOLDS.iter().copied().filter(|t| *t <= top) {
        let fresh = sqlx::query(
            "INSERT INTO budget_alerts (category_id, period_start, threshold) \
             VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
        )
        .bind(category_id)
        .bind(from)
        .bind(t)
        .execute(pool)
        .await?
        .rows_affected()
            == 1;
        if fresh && t == top {
            alert = Some(BudgetAlert {
                category_id,
                name: s.name.clone(),
                icon: s.icon.clone(),
                threshold: t,
                budget: s.budget,
                spent: s.spent,
            });
        }
    }
    Ok(alert)
}

#[cfg(test)]
mod tests {
    use super::reached;

    #[test]
    fn thresholds() {
        assert_eq!(reached(0, 100), None);
        assert_eq!(reached(79, 100), None);
        assert_eq!(reached(80, 100), Some(80));
        assert_eq!(reached(99, 100), Some(80));
        assert_eq!(reached(100, 100), Some(100));
        assert_eq!(reached(500, 100), Some(100));
        assert_eq!(reached(10, 0), None);
    }
}
