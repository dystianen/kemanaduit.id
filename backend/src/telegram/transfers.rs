//! Transfers between wallets on Telegram: `/transfer 500rb dari bca ke gopay`
//! and free text starting with a trigger word ("tf 1jt bca ke jago",
//! "tarik tunai 300rb bca").

use chrono::NaiveDate;

use super::record::app_err;
use crate::{
    domain::{
        groups,
        transfers::{self, TransferInput},
        types::{Source, WalletKind},
        users::User,
        wallets::{self, Wallet},
    },
    error::AppError,
    i18n::plans as txt,
    parser::{
        transfer::{looks_like_transfer, parse_transfer, TransferIntent},
        WalletRef,
    },
    state::AppState,
    util::format_rupiah,
};

/// Source, destination and amount once every part is known.
fn resolve(intent: &TransferIntent, list: &[Wallet]) -> Option<(i64, i64, i64)> {
    let amount = intent.amount?;
    let from = intent.from?;
    let to = intent.to.or_else(|| {
        intent
            .cash_out
            .then(|| {
                list.iter()
                    .find(|w| w.kind == WalletKind::Cash)
                    .map(|w| w.id)
            })
            .flatten()
    })?;
    Some((from, to, amount))
}

fn refs(list: &[Wallet]) -> Vec<WalletRef> {
    list.iter()
        .map(|w| WalletRef {
            id: w.id,
            name: w.name.clone(),
            aliases: w.aliases.clone(),
        })
        .collect()
}

async fn reply(state: &AppState, chat_id: i64, text: &str) -> anyhow::Result<()> {
    state.bot.send_message(chat_id, text, None).await?;
    Ok(())
}

/// Records the transfer and answers with the new balances.
async fn record(
    state: &AppState,
    user: &User,
    chat_id: i64,
    (from, to, amount): (i64, i64, i64),
    intent: &TransferIntent,
    occurred_on: NaiveDate,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    let input = TransferInput {
        from_wallet_id: from,
        to_wallet_id: to,
        amount,
        fee: intent.fee,
        note: intent.note.clone(),
        occurred_on,
    };
    let t = match transfers::create(
        &state.pool,
        &state.crypto,
        gid,
        input,
        Source::Telegram,
        user.id,
        &txt::fee_note(lang),
    )
    .await
    {
        Ok(t) => t,
        Err(AppError::Validation(msg)) => return reply(state, chat_id, &msg.render(lang)).await,
        Err(e) => return Err(app_err(e)),
    };
    let list = wallets::list(&state.pool, gid).await.map_err(app_err)?;
    let balances: Vec<String> = [&t.from_wallet, &t.to_wallet]
        .iter()
        .filter_map(|b| list.iter().find(|w| w.id == b.id))
        .map(|w| txt::balance_line(lang, &w.name, &format_rupiah(w.balance)))
        .collect();
    let fee = (t.fee > 0).then(|| format_rupiah(t.fee));
    let mut text = txt::transfer_recorded(
        lang,
        &t.from_wallet.name,
        &t.to_wallet.name,
        &format_rupiah(t.amount),
        fee.as_deref(),
        &balances.join("\n"),
    );
    let action = crate::domain::progress::Action::Record {
        key: format!("transfer:{}", t.id),
    };
    if let Some(r) =
        crate::domain::progress::reward_logged(&state.pool, user, action, (state.clock)()).await
    {
        text.push_str(&crate::i18n::progress::reward_line(lang, &r));
    }
    reply(state, chat_id, &text).await
}

/// `/transfer …`: explains the format when a part is missing.
pub async fn command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    occurred_on: NaiveDate,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    groups::require_member(&state.pool, gid, user.id)
        .await
        .map_err(app_err)?;
    let Some(arg) = arg.map(str::trim).filter(|a| !a.is_empty()) else {
        return reply(state, chat_id, &txt::transfer_usage(lang)).await;
    };
    let list = wallets::list(&state.pool, gid).await.map_err(app_err)?;
    let intent = parse_transfer(arg, &refs(&list));
    match resolve(&intent, &list) {
        Some(parts) => record(state, user, chat_id, parts, &intent, occurred_on).await,
        None => reply(state, chat_id, &txt::transfer_usage(lang)).await,
    }
}

/// Free text: records a transfer when the message clearly is one (trigger word,
/// amount, two wallets). Returns false to let the normal parser handle it, so
/// "transfer masuk 500rb" stays income.
pub async fn try_text(
    state: &AppState,
    user: &User,
    chat_id: i64,
    text: &str,
    occurred_on: NaiveDate,
) -> anyhow::Result<bool> {
    if !looks_like_transfer(text) {
        return Ok(false);
    }
    groups::require_member(&state.pool, user.active_group_id, user.id)
        .await
        .map_err(app_err)?;
    let list = wallets::list(&state.pool, user.active_group_id)
        .await
        .map_err(app_err)?;
    let intent = parse_transfer(text, &refs(&list));
    let Some(parts) = resolve(&intent, &list) else {
        return Ok(false);
    };
    record(state, user, chat_id, parts, &intent, occurred_on).await?;
    Ok(true)
}
