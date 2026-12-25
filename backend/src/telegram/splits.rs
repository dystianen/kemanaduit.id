//! Split bills on Telegram: `/patungan makan 300rb andi budi` and
//! "makan 300rb dibagi 3".

use chrono::NaiveDate;

use super::record::app_err;
use crate::{
    domain::{
        categories, groups,
        splits::{self, SplitInput, SplitPerson},
        types::TxKind,
        users::User,
        wallets,
    },
    error::AppError,
    i18n::{splits as txt, Lang},
    parser::{
        amount::parse_amount_token,
        parse_message,
        split::{count_phrase, names_after, Sharers},
        ParseContext, ParseOutcome,
    },
    state::AppState,
};

/// `/patungan …`
pub async fn command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    today: NaiveDate,
) -> anyhow::Result<()> {
    let arg = arg.map(str::trim).unwrap_or_default();
    let parsed = if let Some((bill, n)) = count_phrase(arg) {
        Some((bill, Sharers::Count(n)))
    } else {
        let words: Vec<&str> = arg.split_whitespace().collect();
        words
            .iter()
            .position(|w| parse_amount_token(w).is_some())
            .map(|i| {
                let names = names_after(&words, i + 1);
                (words[..=i].join(" "), Sharers::Names(names))
            })
            .filter(|(_, s)| !matches!(s, Sharers::Names(n) if n.is_empty()))
    };
    let text = match parsed {
        Some((bill, sharers)) => split(state, user, &bill, sharers, today).await?,
        None => txt::usage(user.language),
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

/// "makan 300rb dibagi 3": handled here instead of being recorded as a plain
/// expense. `false` when the text is not a split.
pub async fn try_text(
    state: &AppState,
    user: &User,
    chat_id: i64,
    text: &str,
    today: NaiveDate,
) -> anyhow::Result<bool> {
    let Some((bill, n)) = count_phrase(text) else {
        return Ok(false);
    };
    let reply = split(state, user, &bill, Sharers::Count(n), today).await?;
    state.bot.send_message(chat_id, &reply, None).await?;
    Ok(true)
}

async fn split(
    state: &AppState,
    user: &User,
    bill: &str,
    sharers: Sharers,
    today: NaiveDate,
) -> anyhow::Result<String> {
    let lang = user.language;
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
    let Some(p) = parse_message(bill, &ctx).into_iter().find_map(|o| match o {
        ParseOutcome::Parsed(p) if p.kind == TxKind::Expense => Some(p),
        _ => None,
    }) else {
        return Ok(txt::usage(lang));
    };
    let people = match sharers {
        Sharers::Names(names) => names
            .into_iter()
            .map(|name| SplitPerson { name, amount: None })
            .collect(),
        Sharers::Count(n) => {
            // One combined receivable for the unnamed others.
            let (_, each) = match splits::shares(p.amount, true, &vec![None; n - 1]) {
                Ok(v) => v,
                Err(AppError::Validation(m)) => return Ok(m.render(lang)),
                Err(e) => return Err(app_err(e)),
            };
            vec![SplitPerson {
                name: txt::others(lang, n - 1),
                amount: Some(each.iter().sum()),
            }]
        }
    };
    let note = if p.note.trim().is_empty() {
        match lang {
            Lang::Id => "Patungan".to_string(),
            Lang::En => "Split bill".to_string(),
        }
    } else {
        p.note.clone()
    };
    let input = SplitInput {
        note: note.clone(),
        amount: p.amount,
        category_id: p.category_id,
        wallet_id: p.wallet_id,
        occurred_on: today,
        include_me: true,
        people,
    };
    match splits::create(&state.pool, &state.crypto, gid, user.id, lang, input).await {
        Ok(r) => {
            let mut text = txt::done(lang, &note, p.amount, r.my_share, &r.debts);
            let key = r
                .transaction
                .as_ref()
                .map(|t| format!("tx:{}", t.id))
                .or_else(|| r.debts.first().map(|d| format!("debt:{}", d.id)));
            if let Some(key) = key {
                let action = crate::domain::progress::Action::Record { key };
                if let Some(rw) = crate::domain::progress::reward_logged(
                    &state.pool,
                    user,
                    action,
                    (state.clock)(),
                )
                .await
                {
                    text.push_str(&crate::i18n::progress::reward_line(lang, &rw));
                }
            }
            Ok(text)
        }
        Err(AppError::Validation(m)) => Ok(m.render(lang)),
        Err(e) => Err(app_err(e)),
    }
}
