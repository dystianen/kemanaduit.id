use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
    format, keyboards, notify,
};
use crate::{
    domain::{
        categories, groups,
        period::today_in,
        progress,
        prompts::{self, PromptKind},
        receipts, reports,
        transactions::{self, NewTx},
        types::{Source, TxKind},
        users::User,
        wallets,
    },
    error::AppError,
    i18n::{bot::Text, Lang},
    parser::{learnable_keyword, parse_message, wallet_in, ParseContext, ParseOutcome, ParsedTx},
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

    let mut items = Vec::new();
    let mut skipped = Vec::new();
    for outcome in parse_message(text, &ctx) {
        match outcome {
            ParseOutcome::Parsed(p) => items.push(p),
            ParseOutcome::NoAmount { raw } => {
                let raw = raw.trim();
                if !raw.is_empty() {
                    skipped.push(raw.to_string());
                }
            }
        }
    }
    if items.is_empty() {
        state
            .bot
            .send_message(chat_id, Text::NoAmount.get(user.language), None)
            .await?;
        return Ok(());
    }
    for (text, kb) in record_items(state, user, now, occurred_on, items, &skipped).await? {
        state.bot.send_message(chat_id, &text, kb).await?;
    }
    Ok(())
}

/// A bot reply: text plus optional inline keyboard.
pub type Reply = (String, Option<Keyboard>);

/// Saves parsed items in the user's active group. Items without a category
/// become category prompts. Returns the replies to send, in order: the
/// confirmation (with today's totals and budget alerts) first, then one
/// prompt per uncategorised item.
pub async fn record_items(
    state: &AppState,
    user: &User,
    now: DateTime<Utc>,
    occurred_on: NaiveDate,
    items: Vec<ParsedTx>,
    skipped: &[String],
) -> anyhow::Result<Vec<Reply>> {
    let gid = user.active_group_id;
    let lang = user.language;
    let mut saved = Vec::new();
    let mut prompts_to_send = Vec::new();
    let mut rewards = Vec::new();
    for p in items {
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
            &state.crypto,
            gid,
            NewTx {
                kind: p.kind,
                amount: p.amount,
                category_id: p.category_id,
                wallet_id: p.wallet_id,
                note: p.note,
                occurred_on,
                source: Source::Telegram,
                created_by: user.id,
            },
        )
        .await
        .map_err(app_err)?;
        if let Some(r) =
            progress::reward_logged(&state.pool, user, progress::Action::tx(tx.id), now).await
        {
            rewards.push(r);
        }
        saved.push(tx);
    }

    let mut replies = Vec::new();
    let group = shared_group_name(state, user).await?;
    if !saved.is_empty() {
        let today = today_in(&user.timezone, now);
        let totals = reports::totals(&state.pool, gid, today, today)
            .await
            .map_err(app_err)?;
        let mut text = format::recorded(
            lang,
            &saved,
            today,
            totals.income,
            totals.expense,
            group.as_deref(),
        );
        if let Some(r) = progress::Reward::merge(rewards) {
            text.push_str(&crate::i18n::progress::reward_line(lang, &r));
        }
        text.push_str(&format::skipped_line(lang, skipped));
        let alerts = notify::budget_alerts(state, user, gid, &saved).await?;
        if !alerts.is_empty() {
            text.push_str("\n\n");
            text.push_str(&alerts.join("\n"));
        }
        let kb = (saved.len() == 1).then(|| keyboards::tx_actions(lang, saved[0].id));
        replies.push((text, kb));
    }
    if !prompts_to_send.is_empty() {
        let cats = categories::list(&state.pool, gid).await.map_err(app_err)?;
        for (id, p) in prompts_to_send {
            let text = format::category_prompt(lang, group.as_deref(), &p.note, p.amount);
            let kb = keyboards::category_picker(&cats, p.kind, |c| Callback::PromptCategory(id, c));
            replies.push((text, Some(kb)));
        }
    }
    Ok(replies)
}

const PROMPT_TTL_HOURS: i64 = 24;

/// A receipt image the user sent (photo or image file).
pub struct ReceiptImage<'a> {
    pub file_id: &'a str,
    pub mime: &'a str,
    pub size: Option<i64>,
    pub caption: Option<&'a str>,
}

/// Reads a receipt photo with the AI reader and records it as one expense
/// (category prompt when no category fits). A "reading…" message is edited
/// into the result so the chat stays tidy.
pub async fn handle_receipt(
    state: &AppState,
    user: &User,
    chat_id: i64,
    img: ReceiptImage<'_>,
    now: DateTime<Utc>,
    sent_on: NaiveDate,
) -> anyhow::Result<()> {
    let lang = user.language;
    let say = |t: Text| t.get(lang).to_string();
    let Some(reader) = state.receipts.clone() else {
        state
            .bot
            .send_message(chat_id, &say(Text::ReceiptOff), None)
            .await?;
        return Ok(());
    };
    if img
        .size
        .is_some_and(|s| s > crate::ai::MAX_IMAGE_BYTES as i64)
    {
        state
            .bot
            .send_message(chat_id, &say(Text::ReceiptTooBig), None)
            .await?;
        return Ok(());
    }
    let gid = user.active_group_id;
    groups::require_member(&state.pool, gid, user.id)
        .await
        .map_err(app_err)?;
    if !receipts::take_quota(&state.pool, user.id, now)
        .await
        .map_err(app_err)?
    {
        state
            .bot
            .send_message(chat_id, &say(Text::ReceiptLimit), None)
            .await?;
        return Ok(());
    }
    let progress = state
        .bot
        .send_message(chat_id, &say(Text::ReceiptReading), None)
        .await?;
    let fail = |t: Text| async move {
        state
            .bot
            .edit_message(chat_id, progress, t.get(lang), None)
            .await
    };

    let image = match state.bot.download_file(img.file_id).await {
        Ok(b) if b.len() <= crate::ai::MAX_IMAGE_BYTES => b,
        Ok(_) => return fail(Text::ReceiptTooBig).await,
        Err(e) => {
            tracing::warn!(error = %e, "receipt download failed");
            return fail(Text::ReceiptFailed).await;
        }
    };
    let cats = categories::list(&state.pool, gid).await.map_err(app_err)?;
    let draft = match reader
        .read(&image, img.mime, &receipts::expense_names(&cats))
        .await
    {
        Ok(d) => d,
        Err(e) => {
            tracing::warn!(error = %e, "receipt read failed");
            return fail(Text::ReceiptFailed).await;
        }
    };
    let refs = categories::refs(&state.pool, gid).await.map_err(app_err)?;
    let Some(tx) = receipts::to_tx_draft(
        &draft,
        &cats,
        &refs,
        sent_on,
        Text::ReceiptHeader.get(lang).trim_start_matches("🧾 "),
    ) else {
        return fail(Text::ReceiptUnreadable).await;
    };
    let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
    let wallet_id = img.caption.and_then(|c| wallet_in(c, &wals));
    let item = ParsedTx {
        kind: TxKind::Expense,
        amount: tx.amount,
        note: tx.note,
        category_id: tx.category_id,
        wallet_id,
    };
    let mut replies = record_items(state, user, now, tx.occurred_on, vec![item], &[])
        .await?
        .into_iter();
    if let Some((text, kb)) = replies.next() {
        let text = format!("{}\n{text}", Text::ReceiptHeader.get(lang));
        state.bot.edit_message(chat_id, progress, &text, kb).await?;
    }
    for (text, kb) in replies {
        state.bot.send_message(chat_id, &text, kb).await?;
    }
    Ok(())
}

fn prompt_expired(lang: Lang) -> anyhow::Result<Option<String>> {
    Ok(Some(Text::PromptExpired.get(lang).to_string()))
}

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
    let lang = user.language;
    let Some(prompt) = take_live_prompt(state, user, prompt_id, PromptKind::Category, now).await?
    else {
        return prompt_expired(lang);
    };
    let gid = prompt.group_id;
    let (p, occurred_on) = match serde_json::from_value(prompt.payload) {
        Ok(StoredCategoryPayload::Current(c)) => (c.tx, c.occurred_on),
        Ok(StoredCategoryPayload::Legacy(p)) => (p, today_in(&user.timezone, now)),
        Err(e) => {
            tracing::warn!(prompt_id, error = %e, "malformed category prompt payload");
            return prompt_expired(lang);
        }
    };
    // The picker offers both kinds; the chosen category decides which one.
    let kind = match categories::get(&state.pool, gid, category_id).await {
        Ok(c) => c.kind,
        Err(AppError::NotFound) => p.kind, // create() rejects it below
        Err(e) => return Err(app_err(e)),
    };
    let tx = match transactions::create(
        &state.pool,
        &state.crypto,
        gid,
        NewTx {
            kind,
            amount: p.amount,
            category_id: Some(category_id),
            wallet_id: p.wallet_id,
            note: p.note.clone(),
            occurred_on,
            source: Source::Telegram,
            created_by: user.id,
        },
    )
    .await
    {
        Ok(t) => t,
        Err(AppError::Validation(msg)) => return Ok(Some(msg.render(lang))),
        Err(e) => return Err(app_err(e)),
    };
    let mut line = format::card(
        lang,
        format::recorded_header(lang, tx.kind),
        None,
        &tx,
        today_in(&user.timezone, now),
        None,
    );
    if let Some(r) =
        progress::reward_logged(&state.pool, user, progress::Action::tx(tx.id), now).await
    {
        line.push_str(&crate::i18n::progress::reward_line(lang, &r));
    }
    let alerts = notify::budget_alerts(state, user, gid, std::slice::from_ref(&tx)).await?;
    if !alerts.is_empty() {
        line.push_str("\n\n");
        line.push_str(&alerts.join("\n"));
    }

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
                Some(keyboards::tx_actions(lang, tx.id)),
            )
            .await?;
        return Ok(None);
    };

    let cat_name = cats
        .iter()
        .find(|c| c.id == category_id)
        .map(|c| c.name.as_str())
        .unwrap_or(Text::ThisCategory.get(lang));
    let text = format::keyword_question(lang, &line, &keyword, cat_name);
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
        .edit_message(chat_id, message_id, &text, Some(learn_keyboard(lang, kid)))
        .await?;
    Ok(None)
}

fn learn_keyboard(lang: Lang, prompt_id: i64) -> Keyboard {
    vec![vec![
        InlineButton::Callback {
            text: Text::BtnRemember.get(lang).into(),
            data: Callback::LearnKeyword(prompt_id, true).encode(),
        },
        InlineButton::Callback {
            text: Text::BtnDontRemember.get(lang).into(),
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
    let lang = user.language;
    let Some(prompt) = take_live_prompt(state, user, prompt_id, PromptKind::Keyword, now).await?
    else {
        return prompt_expired(lang);
    };
    let gid = prompt.group_id;
    let k: KeywordPayload = match serde_json::from_value(prompt.payload) {
        Ok(k) => k,
        Err(e) => {
            tracing::warn!(prompt_id, error = %e, "malformed keyword prompt payload");
            return prompt_expired(lang);
        }
    };
    let actions = || Some(keyboards::tx_actions(lang, k.tx_id));
    let tx = match transactions::get(&state.pool, &state.crypto, gid, k.tx_id).await {
        Ok(t) => t,
        Err(AppError::NotFound) => {
            state
                .bot
                .edit_message(chat_id, message_id, Text::TxNotFound.get(lang), None)
                .await?;
            return Ok(Some(Text::TxNotFound.get(lang).into()));
        }
        Err(e) => return Err(app_err(e)),
    };
    let line = format::card(
        lang,
        format::recorded_header(lang, tx.kind),
        None,
        &tx,
        today_in(&user.timezone, now),
        None,
    );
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
            let text = format::keyword_learned(lang, &line, &k.keyword, &name);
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
            Ok(Some(msg.render(lang)))
        }
        Err(AppError::NotFound) => {
            state
                .bot
                .edit_message(chat_id, message_id, &line, actions())
                .await?;
            Ok(Some(Text::CategoryNotFound.get(lang).into()))
        }
        Err(e) => Err(app_err(e)),
    }
}
