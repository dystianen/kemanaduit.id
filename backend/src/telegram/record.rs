use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
    format, keyboards,
};
use crate::{
    domain::{
        categories, groups,
        period::today_in,
        prompts::{self, PromptKind},
        reports,
        transactions::{self, NewTx},
        types::Source,
        users::User,
        wallets,
    },
    error::AppError,
    parser::{learnable_keyword, parse_message, ParseContext, ParseOutcome, ParsedTx},
    state::AppState,
};

pub fn app_err(e: AppError) -> anyhow::Error {
    anyhow::anyhow!("{e:?}")
}

/// Name of the user's active group when it is a shared group (bot replies
/// mention it so entries do not land in the wrong group unnoticed).
async fn shared_group_name(state: &AppState, user: &User) -> anyhow::Result<Option<String>> {
    let all = groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?;
    Ok(all
        .into_iter()
        .find(|g| g.id == user.active_group_id && !g.is_personal)
        .map(|g| g.name))
}

/// Records the transactions in `text`. `occurred_on` is the date the message
/// was sent (in the user's timezone); `now` drives expiry and "today" totals.
pub async fn handle_text(
    state: &AppState,
    user: &User,
    chat_id: i64,
    text: &str,
    now: DateTime<Utc>,
    occurred_on: NaiveDate,
) -> anyhow::Result<()> {
    let gid = user.active_group_id;
    groups::require_member(&state.pool, gid, user.id)
        .await
        .map_err(app_err)?;
    let cats = categories::refs(&state.pool, gid).await.map_err(app_err)?;
    let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
    let ctx = ParseContext {
        categories: &cats,
        wallets: &wals,
    };

    let mut saved = Vec::new();
    let mut skipped = Vec::new();
    let mut prompts_to_send = Vec::new();
    for outcome in parse_message(text, &ctx) {
        let p = match outcome {
            ParseOutcome::Parsed(p) => p,
            ParseOutcome::NoAmount { raw } => {
                let raw = raw.trim();
                if !raw.is_empty() {
                    skipped.push(raw.to_string());
                }
                continue;
            }
        };
        if p.category_id.is_none() {
            let payload = serde_json::to_value(CategoryPayload {
                tx: p.clone(),
                occurred_on,
            })?;
            let expires_at = now + Duration::hours(PROMPT_TTL_HOURS);
            let id = prompts::create(
                &state.pool,
                user.id,
                gid,
                PromptKind::Category,
                payload,
                expires_at,
            )
            .await
            .map_err(app_err)?;
            prompts_to_send.push((id, p));
            continue;
        }
        let tx = transactions::create(
            &state.pool,
            gid,
            NewTx {
                kind: p.kind,
                amount: p.amount,
                category_id: p.category_id,
                wallet_id: p.wallet_id,
                note: p.note,
                occurred_on,
                source: Source::Telegram,
                raw_text: Some(p.raw),
                created_by: user.id,
            },
        )
        .await
        .map_err(app_err)?;
        saved.push(tx);
    }

    if saved.is_empty() && prompts_to_send.is_empty() {
        state
            .bot
            .send_message(chat_id, format::NO_AMOUNT, None)
            .await?;
        return Ok(());
    }
    let group = shared_group_name(state, user).await?;
    let group_line = format::group_line(group.as_deref());
    if !saved.is_empty() {
        let today = today_in(&user.timezone, now);
        let expense = reports::totals(&state.pool, gid, today, today)
            .await
            .map_err(app_err)?
            .expense;
        let mut text = format::recorded(&saved, expense);
        text.push_str(&format::skipped_line(&skipped));
        text.push_str(&group_line);
        let kb = (saved.len() == 1).then(|| keyboards::tx_actions(saved[0].id));
        state.bot.send_message(chat_id, &text, kb).await?;
    }
    if !prompts_to_send.is_empty() {
        let cats = categories::list(&state.pool, gid).await.map_err(app_err)?;
        for (id, p) in prompts_to_send {
            let note = if p.note.is_empty() {
                "(tanpa catatan)"
            } else {
                p.note.as_str()
            };
            let text = format!(
                "Masuk kategori apa?\n{note} — {}{group_line}",
                crate::util::format_rupiah(p.amount)
            );
            let kb = keyboards::category_picker(&cats, p.kind, |c| Callback::PromptCategory(id, c));
            state.bot.send_message(chat_id, &text, Some(kb)).await?;
        }
    }
    Ok(())
}

const PROMPT_TTL_HOURS: i64 = 24;
const PROMPT_EXPIRED: &str = "Pertanyaan ini sudah kedaluwarsa";

/// Payload of a category prompt: the parsed item plus the message date.
#[derive(Serialize, Deserialize)]
struct CategoryPayload {
    tx: ParsedTx,
    occurred_on: NaiveDate,
}

/// Prompts stored before `occurred_on` existed hold a bare `ParsedTx`.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredCategoryPayload {
    Current(CategoryPayload),
    Legacy(ParsedTx),
}

#[derive(Serialize, Deserialize)]
struct KeywordPayload {
    category_id: i64,
    keyword: String,
    tx_id: i64,
}

/// Takes the prompt (single use) and returns it only if it is of the right kind,
/// not expired, and its group still has the user as a member.
async fn take_live_prompt(
    state: &AppState,
    user: &User,
    id: i64,
    kind: PromptKind,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<prompts::Prompt>> {
    let Some(p) = prompts::take(&state.pool, id, user.id)
        .await
        .map_err(app_err)?
    else {
        return Ok(None);
    };
    if !p.is_kind(kind) || p.expires_at <= now {
        return Ok(None);
    }
    match groups::require_member(&state.pool, p.group_id, user.id).await {
        Ok(_) => Ok(Some(p)),
        Err(AppError::NotFound) => Ok(None),
        Err(e) => Err(app_err(e)),
    }
}

/// Callback `pc`: the user picked a category for a pending transaction.
pub async fn handle_prompt_category(
    state: &AppState,
    user: &User,
    (chat_id, message_id): (i64, i64),
    prompt_id: i64,
    category_id: i64,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<String>> {
    let Some(prompt) = take_live_prompt(state, user, prompt_id, PromptKind::Category, now).await?
    else {
        return Ok(Some(PROMPT_EXPIRED.into()));
    };
    let gid = prompt.group_id;
    let (p, occurred_on) = match serde_json::from_value(prompt.payload) {
        Ok(StoredCategoryPayload::Current(c)) => (c.tx, c.occurred_on),
        Ok(StoredCategoryPayload::Legacy(p)) => (p, today_in(&user.timezone, now)),
        Err(e) => {
            tracing::warn!(prompt_id, error = %e, "malformed category prompt payload");
            return Ok(Some(PROMPT_EXPIRED.into()));
        }
    };
    let tx = match transactions::create(
        &state.pool,
        gid,
        NewTx {
            kind: p.kind,
            amount: p.amount,
            category_id: Some(category_id),
            wallet_id: p.wallet_id,
            note: p.note.clone(),
            occurred_on,
            source: Source::Telegram,
            raw_text: Some(p.raw.clone()),
            created_by: user.id,
        },
    )
    .await
    {
        Ok(t) => t,
        Err(AppError::Validation(msg)) => return Ok(Some(msg)),
        Err(e) => return Err(app_err(e)),
    };
    let line = format!("✅ {}", format::tx_line(&tx));

    let cats = categories::list(&state.pool, gid).await.map_err(app_err)?;
    let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
    let refs = categories::refs(&state.pool, gid).await.map_err(app_err)?;
    let ctx = ParseContext {
        categories: &refs,
        wallets: &wals,
    };
    let keyword = learnable_keyword(&p.note, &ctx)
        .filter(|kw| kw.chars().count() <= categories::MAX_KEYWORD_CHARS)
        .filter(|kw| !cats.iter().any(|c| c.keywords.iter().any(|k| k == kw)));
    let Some(keyword) = keyword else {
        state
            .bot
            .edit_message(
                chat_id,
                message_id,
                &line,
                Some(keyboards::tx_actions(tx.id)),
            )
            .await?;
        return Ok(None);
    };

    let cat_name = cats
        .iter()
        .find(|c| c.id == category_id)
        .map(|c| c.name.as_str())
        .unwrap_or("kategori ini");
    let text = format!("{line}\nIngat \"{keyword}\" → {cat_name}?");
    let payload = serde_json::to_value(KeywordPayload {
        category_id,
        keyword,
        tx_id: tx.id,
    })?;
    let kid = prompts::create(
        &state.pool,
        user.id,
        gid,
        PromptKind::Keyword,
        payload,
        now + Duration::hours(PROMPT_TTL_HOURS),
    )
    .await
    .map_err(app_err)?;
    state
        .bot
        .edit_message(chat_id, message_id, &text, Some(learn_keyboard(kid)))
        .await?;
    Ok(None)
}

fn learn_keyboard(prompt_id: i64) -> Keyboard {
    vec![vec![
        InlineButton::Callback {
            text: "Ya".into(),
            data: Callback::LearnKeyword(prompt_id, true).encode(),
        },
        InlineButton::Callback {
            text: "Tidak".into(),
            data: Callback::LearnKeyword(prompt_id, false).encode(),
        },
    ]]
}

/// Callback `kw`: the user answered whether to remember the keyword.
pub async fn handle_learn_keyword(
    state: &AppState,
    user: &User,
    (chat_id, message_id): (i64, i64),
    prompt_id: i64,
    yes: bool,
    now: DateTime<Utc>,
) -> anyhow::Result<Option<String>> {
    let Some(prompt) = take_live_prompt(state, user, prompt_id, PromptKind::Keyword, now).await?
    else {
        return Ok(Some(PROMPT_EXPIRED.into()));
    };
    let gid = prompt.group_id;
    let k: KeywordPayload = match serde_json::from_value(prompt.payload) {
        Ok(k) => k,
        Err(e) => {
            tracing::warn!(prompt_id, error = %e, "malformed keyword prompt payload");
            return Ok(Some(PROMPT_EXPIRED.into()));
        }
    };
    let actions = || Some(keyboards::tx_actions(k.tx_id));
    let tx = match transactions::get(&state.pool, gid, k.tx_id).await {
        Ok(t) => t,
        Err(AppError::NotFound) => {
            state
                .bot
                .edit_message(chat_id, message_id, "Transaksi tidak ditemukan", None)
                .await?;
            return Ok(Some("Transaksi tidak ditemukan".into()));
        }
        Err(e) => return Err(app_err(e)),
    };
    let line = format!("✅ {}", format::tx_line(&tx));
    if !yes {
        state
            .bot
            .edit_message(chat_id, message_id, &line, actions())
            .await?;
        return Ok(None);
    }
    match categories::add_keyword(&state.pool, gid, k.category_id, &k.keyword).await {
        Ok(()) => {
            let name = categories::get(&state.pool, gid, k.category_id)
                .await
                .map_err(app_err)?
                .name;
            let text = format!("{line}\n🧠 Oke, \"{}\" sekarang masuk {name}.", k.keyword);
            state
                .bot
                .edit_message(chat_id, message_id, &text, actions())
                .await?;
            Ok(None)
        }
        Err(AppError::Validation(msg)) => {
            state
                .bot
                .edit_message(chat_id, message_id, &line, actions())
                .await?;
            Ok(Some(msg))
        }
        Err(AppError::NotFound) => {
            state
                .bot
                .edit_message(chat_id, message_id, &line, actions())
                .await?;
            Ok(Some("Kategori tidak ditemukan".into()))
        }
        Err(e) => Err(app_err(e)),
    }
}
