use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{
        groups::{self, GroupSummary, Member},
        invites::{self, Invite, InvitePreview},
    },
    error::AppResult,
    state::AppState,
};

#[derive(Deserialize)]
pub struct NameInput {
    pub name: String,
}

#[derive(Deserialize)]
pub struct InviteInput {
    pub label: Option<String>,
}

pub async fn list(
    State(state): State<AppState>,
    cu: CurrentUser,
) -> AppResult<Json<Vec<GroupSummary>>> {
    Ok(Json(groups::list_for_user(&state.pool, cu.user.id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    cu: CurrentUser,
    ApiJson(input): ApiJson<NameInput>,
) -> AppResult<(StatusCode, Json<GroupSummary>)> {
    let group = groups::create_shared(&state.pool, cu.user.id, &input.name).await?;
    Ok((StatusCode::CREATED, Json(group)))
}

pub async fn rename(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<NameInput>,
) -> AppResult<Json<GroupSummary>> {
    groups::require_owner(&state.pool, gid, cu.user.id).await?;
    Ok(Json(groups::rename(&state.pool, gid, &input.name).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<StatusCode> {
    groups::delete(&state.pool, gid, cu.user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn members(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<Member>>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        groups::list_members(&state.pool, &state.crypto, gid).await?,
    ))
}

pub async fn remove_member(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, uid)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    groups::remove_member(&state.pool, gid, cu.user.id, uid).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_invites(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
) -> AppResult<Json<Vec<Invite>>> {
    groups::require_owner(&state.pool, gid, cu.user.id).await?;
    Ok(Json(
        invites::list_active(&state.pool, &state.crypto, &state.config, gid).await?,
    ))
}

pub async fn create_invite(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(input): ApiJson<InviteInput>,
) -> AppResult<(StatusCode, Json<Invite>)> {
    let invite = invites::create(
        &state.pool,
        &state.crypto,
        &state.config,
        gid,
        cu.user.id,
        input.label.as_deref(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(invite)))
}

pub async fn revoke_invite(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, token)): Path<(i64, String)>,
) -> AppResult<StatusCode> {
    groups::require_owner(&state.pool, gid, cu.user.id).await?;
    invites::revoke(&state.pool, gid, &token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn preview_invite(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> AppResult<Json<InvitePreview>> {
    Ok(Json(
        invites::preview(&state.pool, &state.crypto, &token).await?,
    ))
}

pub async fn accept_invite(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(token): Path<String>,
) -> AppResult<Json<GroupSummary>> {
    Ok(Json(
        invites::accept(&state.pool, &token, cu.user.id).await?,
    ))
}
