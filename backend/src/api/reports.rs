use axum::{
    extract::{Path, State},
    Json,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::extract::{ApiQuery, CurrentUser};
use crate::{
    domain::{
        budgets::{self, BudgetStatus},
        groups,
        reports::{self, CategoryTotal, DailyTotal, MAX_DAILY_DAYS},
        transactions::{self, TxFilter, TxView},
        types::TxKind,
        wallets,
    },
    error::AppResult,
    state::AppState,
};

const RECENT_LIMIT: i64 = 12;

#[derive(Deserialize)]
pub struct RangeQuery {
    from: NaiveDate,
    to: NaiveDate,
}

#[derive(Deserialize)]
pub struct DailyQuery {
    kind: TxKind,
    from: NaiveDate,
    to: NaiveDate,
}

#[derive(Serialize)]
pub struct WalletBalance {
    id: i64,
    name: String,
    kind: crate::domain::types::WalletKind,
    balance: i64,
}

#[derive(Serialize)]
pub struct Overview {
    income: i64,
    expense: i64,
    net: i64,
    total_balance: i64,
    wallets: Vec<WalletBalance>,
    recent: Vec<TxView>,
}

#[derive(Serialize)]
pub struct Summary {
    income: i64,
    expense: i64,
    net: i64,
    expense_by_category: Vec<CategoryTotal>,
    income_by_category: Vec<CategoryTotal>,
}

pub async fn overview(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> AppResult<Json<Overview>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    reports::validate_range(q.from, q.to, None)?;
    let totals = reports::totals(&state.pool, gid, q.from, q.to).await?;
    let wallets: Vec<WalletBalance> = wallets::list(&state.pool, gid)
        .await?
        .into_iter()
        .map(|w| WalletBalance {
            id: w.id,
            name: w.name,
            kind: w.kind,
            balance: w.balance,
        })
        .collect();
    let recent = transactions::list(
        &state.pool,
        &state.crypto,
        gid,
        &TxFilter {
            limit: Some(RECENT_LIMIT),
            ..TxFilter::default()
        },
    )
    .await?
    .items;
    Ok(Json(Overview {
        income: totals.income,
        expense: totals.expense,
        net: totals.net,
        total_balance: wallets
            .iter()
            .fold(0_i64, |acc, w| acc.saturating_add(w.balance)),
        wallets,
        recent,
    }))
}

pub async fn summary(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> AppResult<Json<Summary>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    reports::validate_range(q.from, q.to, None)?;
    let totals = reports::totals(&state.pool, gid, q.from, q.to).await?;
    let expense_by_category =
        reports::by_category(&state.pool, gid, TxKind::Expense, q.from, q.to).await?;
    let income_by_category =
        reports::by_category(&state.pool, gid, TxKind::Income, q.from, q.to).await?;
    Ok(Json(Summary {
        income: totals.income,
        expense: totals.expense,
        net: totals.net,
        expense_by_category,
        income_by_category,
    }))
}

/// Insights for `from..=to` compared with the period before (max one year).
pub async fn insights(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> AppResult<Json<crate::domain::insights::Insights>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    reports::validate_range(q.from, q.to, Some(366))?;
    let start = u32::try_from(cu.user.period_start_day).unwrap_or(1);
    Ok(Json(
        crate::domain::insights::compute(&state.pool, gid, q.from, q.to, start).await?,
    ))
}

#[derive(Deserialize)]
pub struct TrendQuery {
    to: NaiveDate,
    #[serde(default = "six")]
    periods: u32,
}

fn six() -> u32 {
    6
}

/// Income and expense per monthly period (the user's start day), oldest first.
pub async fn trend(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<TrendQuery>,
) -> AppResult<Json<Vec<reports::PeriodTotals>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let start = u32::try_from(cu.user.period_start_day).unwrap_or(1);
    Ok(Json(
        reports::trend(&state.pool, gid, q.to, start, q.periods).await?,
    ))
}

pub async fn daily(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<DailyQuery>,
) -> AppResult<Json<Vec<DailyTotal>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    reports::validate_range(q.from, q.to, Some(MAX_DAILY_DAYS))?;
    Ok(Json(
        reports::daily(&state.pool, gid, q.kind, q.from, q.to).await?,
    ))
}

pub async fn budgets(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> AppResult<Json<Vec<BudgetStatus>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    reports::validate_range(q.from, q.to, None)?;
    Ok(Json(budgets::status(&state.pool, gid, q.from, q.to).await?))
}
