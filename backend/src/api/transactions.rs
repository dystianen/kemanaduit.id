use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::Deserialize;

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::{
    domain::{
        categories, groups, period,
        transactions::{self, DeletedVia, NewTx, TxFilter, TxPage, TxPatch, TxView},
        transfers::{self, TransferFilter},
        types::{Source, TxKind},
        wallets,
    },
    error::{AppError, AppResult},
    export::{self, xlsx, ActiveFilters, ExportOptions, ExportSummary},
    i18n::{Lang, Msg},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateBody {
    pub kind: TxKind,
    pub amount: i64,
    pub category_id: Option<i64>,
    pub wallet_id: Option<i64>,
    #[serde(default)]
    pub note: String,
    pub occurred_on: Option<NaiveDate>,
}

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(filter): ApiQuery<TxFilter>,
) -> AppResult<Json<TxPage>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transactions::list(&state.pool, &state.crypto, gid, &filter).await?,
    ))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<CreateBody>,
) -> AppResult<(StatusCode, Json<TxView>)> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let occurred_on = body
        .occurred_on
        .unwrap_or_else(|| period::today_in(&cu.user.timezone, Utc::now()));
    let new = NewTx {
        kind: body.kind,
        amount: body.amount,
        category_id: body.category_id,
        wallet_id: body.wallet_id,
        note: body.note,
        occurred_on,
        source: Source::Web,
        created_by: cu.user.id,
    };
    let tx = transactions::create(&state.pool, &state.crypto, gid, new).await?;
    crate::domain::progress::reward_logged(
        &state.pool,
        &cu.user,
        crate::domain::progress::Action::tx(tx.id),
        (state.clock)(),
    )
    .await;
    // Budget alerts go to the author's Telegram without delaying the response.
    {
        let (state, user, tx) = (state.clone(), cu.user.clone(), tx.clone());
        tokio::spawn(async move {
            crate::telegram::notify::alert_after_web_create(&state, &user, gid, &tx).await;
        });
    }
    Ok((StatusCode::CREATED, Json(tx)))
}

pub async fn get(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<Json<TxView>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transactions::get(&state.pool, &state.crypto, gid, id).await?,
    ))
}

pub async fn update(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(patch): ApiJson<TxPatch>,
) -> AppResult<Json<TxView>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transactions::update(&state.pool, &state.crypto, gid, id, patch, cu.user.id).await?,
    ))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    transactions::delete(&state.pool, gid, id, Some(cu.user.id), DeletedVia::Web).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Undoes a delete made in the last 30 days.
pub async fn restore(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
) -> AppResult<Json<TxView>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        transactions::restore(&state.pool, &state.crypto, gid, id, cu.user.id).await?,
    ))
}

/// Name for a filter id; an id outside the group (no rows can match) is shown as such.
fn label_or_unknown<T>(
    lang: Lang,
    r: AppResult<T>,
    name: impl FnOnce(T) -> String,
) -> AppResult<String> {
    match r {
        Ok(v) => Ok(name(v)),
        Err(AppError::NotFound) => Ok(export::labels(lang).unknown.to_string()),
        Err(e) => Err(e),
    }
}

/// `GET /groups/{gid}/transactions/export`: the filtered list as an .xlsx file.
/// Row contents are never logged.
pub async fn export(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiQuery(filter): ApiQuery<TxFilter>,
) -> AppResult<impl IntoResponse> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    if let (Some(from), Some(to)) = (filter.from, filter.to) {
        if from > to {
            return Err(AppError::Validation(Msg::FromAfterTo));
        }
    }
    let shared = !groups::is_personal(&state.pool, gid).await?;
    let lang = cu.user.language;

    let mut active = ActiveFilters {
        kind: filter.kind,
        q: filter.q.clone(),
        ..Default::default()
    };
    if let Some(id) = filter.category_id {
        let r = categories::get(&state.pool, gid, id).await;
        active.category = Some(label_or_unknown(lang, r, |c| c.name)?);
    }
    if let Some(id) = filter.wallet_id {
        let r = wallets::get(&state.pool, gid, id).await;
        active.wallet = Some(label_or_unknown(lang, r, |w| w.name)?);
    }
    if let Some(uid) = filter.created_by {
        let members = groups::list_members(&state.pool, &state.crypto, gid).await?;
        let found = members.into_iter().find(|m| m.user_id == uid);
        active.created_by = Some(label_or_unknown(
            lang,
            found.ok_or(AppError::NotFound),
            |m| m.display_name,
        )?);
    }

    let mut txs = transactions::list_for_export(
        &state.pool,
        &state.crypto,
        gid,
        &filter,
        export::MAX_ROWS as i64 + 1,
    )
    .await?;
    let truncated = txs.len() > export::MAX_ROWS;
    txs.truncate(export::MAX_ROWS);

    // Transfers are neither income nor expense: they only join an export that
    // is not narrowed to a kind, category or search term.
    let transfer_rows = if filter.kind.is_none()
        && filter.category_id.is_none()
        && filter.q.as_deref().is_none_or(|q| q.trim().is_empty())
    {
        let all = transfers::list(
            &state.pool,
            &state.crypto,
            gid,
            &TransferFilter {
                from: filter.from,
                to: filter.to,
                limit: Some(export::MAX_ROWS as i64),
            },
        )
        .await?;
        all.into_iter()
            .filter(|t| {
                filter
                    .wallet_id
                    .is_none_or(|w| t.from_wallet.id == w || t.to_wallet.id == w)
                    && filter.created_by.is_none_or(|u| t.created_by.id == u)
            })
            .collect()
    } else {
        Vec::new()
    };

    let opts = ExportOptions {
        shared,
        truncated,
        from: filter.from,
        to: filter.to,
        filters: export::describe_filters(lang, &active),
        generated_at: (state.clock)(),
        timezone: cu.user.timezone.clone(),
        lang,
    };
    let bytes = tokio::task::spawn_blocking(move || {
        let summary = ExportSummary::from_rows(&txs, lang);
        xlsx::build_workbook(&txs, &transfer_rows, &summary, &opts)
    })
    .await
    .map_err(|e| AppError::Internal(anyhow::anyhow!("export task failed: {e}")))??;

    let disposition = format!(
        "attachment; filename=\"{}\"",
        export::filename(lang, filter.from, filter.to)
    );
    Ok((
        [
            (header::CONTENT_TYPE, export::CONTENT_TYPE.to_string()),
            (header::CONTENT_DISPOSITION, disposition),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        bytes,
    ))
}
