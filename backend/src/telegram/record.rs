use chrono::{DateTime, Utc};

use super::{format, keyboards};
use crate::{
    domain::{
        categories, groups,
        period::today_in,
        reports,
        transactions::{self, NewTx},
        types::Source,
        users::User,
        wallets,
    },
    error::AppError,
    parser::{parse_message, ParseContext, ParseOutcome},
    state::AppState,
};

pub fn app_err(e: AppError) -> anyhow::Error {
    anyhow::anyhow!("{e:?}")
}

pub async fn handle_text(
    state: &AppState,
    user: &User,
    chat_id: i64,
    text: &str,
    now: DateTime<Utc>,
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
    let today = today_in(&user.timezone, now);

    let mut saved = Vec::new();
    for outcome in parse_message(text, &ctx) {
        let ParseOutcome::Parsed(p) = outcome else {
            continue;
        };
        let tx = transactions::create(
            &state.pool,
            gid,
            NewTx {
                kind: p.kind,
                amount: p.amount,
                category_id: p.category_id,
                wallet_id: p.wallet_id,
                note: p.note,
                occurred_on: today,
                source: Source::Telegram,
                raw_text: Some(p.raw),
                created_by: user.id,
            },
        )
        .await
        .map_err(app_err)?;
        saved.push(tx);
    }

    if saved.is_empty() {
        state
            .bot
            .send_message(chat_id, format::NO_AMOUNT, None)
            .await?;
        return Ok(());
    }
    let expense = reports::totals(&state.pool, gid, today, today)
        .await
        .map_err(app_err)?
        .expense;
    let kb = (saved.len() == 1).then(|| keyboards::tx_actions(saved[0].id));
    state
        .bot
        .send_message(chat_id, &format::recorded(&saved, expense), kb)
        .await?;
    Ok(())
}
