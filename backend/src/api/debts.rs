use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        debts::{self, Actor, Debt, DebtInput, DebtTotals, PayInput},
        groups, period,
        transactions::DeletedVia,
        types::Source,
        users::User,
    },
    error::AppResult,
    state::AppState,
};

fn actor(user: &User) -> Actor {
    Actor {
        user_id: user.id,
        lang: user.language,
        source: Source::Web,
        today: period::today_in(&user.timezone, Utc::now()),
    }
}

#[derive(Serialize)]
pub struct DebtList {
    totals: DebtTotals,
    items: Vec<Debt>,
}

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<DebtList>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(DebtList {
        totals: debts::totals(&state.pool, gid).await?,
        items: debts::list(&state.pool, gid).await?,
    }))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<DebtInput>,
) -> AppResult<(StatusCode, Json<Debt>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let debt = debts::create(&state.pool, &state.crypto, gid, &actor(&cu.user), input).await?;
    Ok((StatusCode::CREATED, Json(debt)))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(input): ApiJson<DebtInput>,
) -> AppResult<Json<Debt>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(debts::update(&state.pool, gid, id, input).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    debts::delete(&state.pool, gid, id, cu.user.id, DeletedVia::Web).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct PayBody {
    /// Omitted or `null`: pay off what is left.
    #[serde(default)]
    amount: Option<i64>,
    #[serde(default)]
    paid_on: Option<NaiveDate>,
    /// Also record the payment in this wallet; omitted or `null`: not in a wallet.
    #[serde(default)]
    wallet_id: Option<i64>,
}

pub async fn pay(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(body): ApiJson<PayBody>,
) -> AppResult<(StatusCode, Json<Debt>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let input = PayInput {
        amount: body.amount,
        paid_on: body.paid_on,
        wallet_id: body.wallet_id,
    };
    let debt = debts::pay(&state.pool, &state.crypto, gid, id, &actor(&cu.user), input).await?;
    Ok((StatusCode::CREATED, Json(debt)))
}

pub async fn delete_payment(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id, payment)): Path<(i64, i64, i64)>,
) -> AppResult<Json<Debt>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        debts::delete_payment(&state.pool, gid, id, payment, cu.user.id, DeletedVia::Web).await?,
    ))
}
