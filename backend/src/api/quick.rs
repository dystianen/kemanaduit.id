//! Quick entry: the app's "type it like a chat" box. The same parser as the
//! Telegram bot reads the text; the client shows the result and saves each
//! item through the normal create-transaction endpoint.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

use super::extract::{ApiJson, CurrentUser};
use crate::{
    domain::{categories, groups, types::TxKind, wallets},
    error::AppResult,
    parser::{learnable_keyword, parse_message, ParseContext, ParseOutcome},
    state::AppState,
};

/// Longer input is cut here: a quick entry is a few lines, not a document.
const MAX_TEXT_CHARS: usize = 2000;

#[derive(Debug, Deserialize)]
pub struct ParseBody {
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct ParsedItem {
    pub kind: TxKind,
    pub amount: i64,
    pub note: String,
    pub category_id: Option<i64>,
    pub wallet_id: Option<i64>,
    /// Word worth remembering for the category the user picks, when the parser
    /// found none (the bot's "remember this?" question).
    pub keyword: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ParseResult {
    pub items: Vec<ParsedItem>,
    /// Parts without an amount, as typed.
    pub skipped: Vec<String>,
}

/// `POST /groups/{gid}/quick/parse`: read-only, nothing is saved.
pub async fn parse(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path(gid): Path<i64>,
    ApiJson(body): ApiJson<ParseBody>,
) -> AppResult<Json<ParseResult>> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    let text: String = body.text.chars().take(MAX_TEXT_CHARS).collect();
    let cats = categories::refs(&state.pool, gid).await?;
    let wals = wallets::refs(&state.pool, gid).await?;
    let ctx = ParseContext {
        categories: &cats,
        wallets: &wals,
    };
    let known = |kw: &str| cats.iter().any(|c| c.keywords.iter().any(|k| k == kw));

    let mut items = Vec::new();
    let mut skipped = Vec::new();
    for outcome in parse_message(&text, &ctx) {
        match outcome {
            ParseOutcome::Parsed(p) => {
                let keyword = if p.category_id.is_none() {
                    learnable_keyword(&p.note, &ctx)
                        .filter(|kw| kw.chars().count() <= categories::MAX_KEYWORD_CHARS)
                        .filter(|kw| !known(kw))
                } else {
                    None
                };
                items.push(ParsedItem {
                    kind: p.kind,
                    amount: p.amount,
                    note: p.note,
                    category_id: p.category_id,
                    wallet_id: p.wallet_id,
                    keyword,
                });
            }
            ParseOutcome::NoAmount { raw } => {
                let raw = raw.trim();
                if !raw.is_empty() {
                    skipped.push(raw.to_string());
                }
            }
        }
    }
    Ok(Json(ParseResult { items, skipped }))
}

#[derive(Debug, Deserialize)]
pub struct KeywordBody {
    pub keyword: String,
}

/// `POST /groups/{gid}/categories/{id}/keywords`: adds one keyword (the
/// answer to "remember this word?"). Already there: no change.
pub async fn add_keyword(
    State(state): State<AppState>,
    cu: CurrentUser,
    Path((gid, id)): Path<(i64, i64)>,
    ApiJson(body): ApiJson<KeywordBody>,
) -> AppResult<StatusCode> {
    groups::require_member(&state.pool, gid, cu.user.id).await?;
    categories::add_keyword(&state.pool, gid, id, &body.keyword).await?;
    Ok(StatusCode::NO_CONTENT)
}
