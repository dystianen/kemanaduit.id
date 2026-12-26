//! Read/maintenance bot commands: /saldo, /hari, /minggu, /bulan, /undo,
//! /hapus, /edit, /grup, /gajian, /bahasa and the `g:` / `lg:` callbacks.
use chrono::{Datelike, NaiveDate};

use super::{callbacks::Callback, client::InlineButton, format, keyboards, record::app_err};
use crate::{
    domain::{
        groups,
        period::{self, Period},
        reports,
        transactions::{self, DeletedVia, TxPatch, TxView},
        types::TxKind,
        users::{self, User},
        wallets,
    },
    error::{AppError, AppResult},
    i18n::{
        bot::{self, SummarySpan, Text},
        Lang,
    },
    parser::amount::extract_amount,
    state::AppState,
    util::format_rupiah,
};

fn short_date(lang: Lang, d: NaiveDate) -> String {
    format!(
        "{:02} {}",
        d.day(),
        bot::month_short(lang, d.month0() as usize)
    )
}

fn date_label(lang: Lang, from: NaiveDate, to: NaiveDate) -> String {
    if from == to {
        short_date(lang, from)
    } else {
        format!("{}–{}", short_date(lang, from), short_date(lang, to))
    }
}

/// Range label with the year, e.g. `25 Nov – 24 Des 2026`.
fn range_label(lang: Lang, from: NaiveDate, to: NaiveDate) -> String {
    format!(
        "{} – {} {}",
        short_date(lang, from),
        short_date(lang, to),
        to.year()
    )
}

fn clean_id(raw: &str) -> &str {
    raw.trim().trim_start_matches('#')
}

fn not_found(lang: Lang, id: &str) -> String {
    format::not_found(lang, id)
}

async fn group_name(state: &AppState, user: &User) -> anyhow::Result<String> {
    let all = groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?;
    Ok(all
        .into_iter()
        .find(|g| g.id == user.active_group_id)
        .map(|g| g.name)
        .unwrap_or_default())
}

pub async fn saldo(state: &AppState, user: &User, chat_id: i64) -> anyhow::Result<()> {
    let name = group_name(state, user).await?;
    let list = wallets::list(&state.pool, user.active_group_id)
        .await
        .map_err(app_err)?;
    let mut lines = vec![bot::balances_title(user.language, &name), String::new()];
    let mut total: i64 = 0;
    for w in &list {
        lines.push(format!("{}: {}", w.name, format_rupiah(w.balance)));
        total = total.saturating_add(w.balance);
    }
    if !list.is_empty() {
        lines.push(String::new());
    }
    lines.push(format!("Total: {}", format_rupiah(total)));
    state
        .bot
        .send_message(chat_id, &lines.join("\n"), None)
        .await?;
    Ok(())
}

pub async fn summary(state: &AppState, user: &User, chat_id: i64, p: Period) -> anyhow::Result<()> {
    let today = period::today_in(&user.timezone, (state.clock)());
    let start_day = u32::try_from(user.period_start_day).unwrap_or(1);
    let (from, to) = period::range(p, today, start_day);
    let gid = user.active_group_id;
    let totals = reports::totals(&state.pool, gid, from, to)
        .await
        .map_err(app_err)?;
    let cats = reports::by_category(&state.pool, gid, TxKind::Expense, from, to)
        .await
        .map_err(app_err)?;
    let lang = user.language;
    let span = match p {
        Period::Day => SummarySpan::Today,
        Period::Week => SummarySpan::ThisWeek,
        Period::Month | Period::Year => SummarySpan::ThisMonth,
    };
    let mut text = format!(
        "{}\n{}\n\n",
        bot::summary_title(lang, span),
        date_label(lang, from, to)
    );
    if totals.income == 0 && totals.expense == 0 {
        text.push_str(Text::NoTxInPeriod.get(lang));
        state.bot.send_message(chat_id, &text, None).await?;
        return Ok(());
    }
    text.push_str(&format!(
        "{}: {}\n{}: {}\n{}: {}",
        Text::Income.get(lang),
        format_rupiah(totals.income),
        Text::Expense.get(lang),
        format_rupiah(totals.expense),
        Text::Net.get(lang),
        format::signed_rupiah(totals.net),
    ));
    if !cats.is_empty() {
        text.push_str("\n\n");
        text.push_str(Text::TopExpenses.get(lang));
        let mut top: Vec<_> = cats.iter().collect();
        top.sort_by_key(|c| std::cmp::Reverse(c.total));
        for (i, c) in top.iter().take(3).enumerate() {
            text.push_str(&format!(
                "\n{}. {} {}: {}",
                i + 1,
                c.icon,
                c.name,
                format_rupiah(c.total)
            ));
        }
    }
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

pub async fn undo(state: &AppState, user: &User, chat_id: i64) -> anyhow::Result<()> {
    let gid = user.active_group_id;
    let lang = user.language;
    let nothing = || Text::NothingToUndo.get(lang).to_string();
    let text = match transactions::latest_by_user(&state.pool, &state.crypto, gid, user.id)
        .await
        .map_err(app_err)?
    {
        None => nothing(),
        Some(tx) => {
            match transactions::delete(&state.pool, gid, tx.id, Some(user.id), DeletedVia::Telegram)
                .await
            {
                Ok(()) => format!(
                    "{}\n{}",
                    Text::LastTxUndone.get(lang),
                    format::compact_line(lang, &tx)
                ),
                Err(AppError::NotFound) => nothing(),
                Err(e) => return Err(app_err(e)),
            }
        }
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

async fn find_tx(state: &AppState, user: &User, raw_id: &str) -> anyhow::Result<Option<TxView>> {
    transactions::get_by_short_id(
        &state.pool,
        &state.crypto,
        user.active_group_id,
        clean_id(raw_id),
    )
    .await
    .map_err(app_err)
}

pub async fn hapus(
    state: &AppState,
    user: &User,
    chat_id: i64,
    raw_id: &str,
) -> anyhow::Result<()> {
    let gid = user.active_group_id;
    let lang = user.language;
    let text = match find_tx(state, user, raw_id).await? {
        None => not_found(lang, clean_id(raw_id)),
        Some(tx) => {
            match transactions::delete(&state.pool, gid, tx.id, Some(user.id), DeletedVia::Telegram)
                .await
            {
                Ok(()) => format!(
                    "{}\n{}",
                    Text::TxDeleted.get(lang),
                    format::compact_line(lang, &tx)
                ),
                Err(AppError::NotFound) => not_found(lang, clean_id(raw_id)),
                Err(e) => return Err(app_err(e)),
            }
        }
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

pub async fn edit(
    state: &AppState,
    user: &User,
    chat_id: i64,
    raw_id: &str,
    arg: &str,
) -> anyhow::Result<()> {
    let gid = user.active_group_id;
    let id = clean_id(raw_id);
    let lang = user.language;
    let text = match find_tx(state, user, raw_id).await? {
        None => not_found(lang, id),
        Some(tx) => {
            let patch = match extract_amount(arg) {
                Some((amount, rest)) if rest.trim().is_empty() => TxPatch {
                    amount: Some(amount),
                    ..Default::default()
                },
                _ => TxPatch {
                    note: Some(arg.trim().to_string()),
                    ..Default::default()
                },
            };
            let res: AppResult<TxView> =
                transactions::update(&state.pool, &state.crypto, gid, tx.id, patch, user.id).await;
            match res {
                Ok(updated) => format!(
                    "{}\n{}",
                    Text::TxUpdated.get(lang),
                    format::compact_line(lang, &updated)
                ),
                Err(AppError::NotFound) => not_found(lang, id),
                Err(AppError::Validation(msg)) => msg.render(lang),
                Err(e) => return Err(app_err(e)),
            }
        }
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

pub async fn grup(state: &AppState, user: &User, chat_id: i64) -> anyhow::Result<()> {
    let all = groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?;
    let active = all
        .iter()
        .find(|g| g.id == user.active_group_id)
        .map(|g| g.name.as_str())
        .unwrap_or_default();
    let text = bot::group_picker(user.language, active);
    let kb: Vec<Vec<InlineButton>> = all
        .iter()
        .map(|g| {
            let label = if g.id == user.active_group_id {
                format!("✅ {}", g.name)
            } else {
                g.name.clone()
            };
            vec![InlineButton::Callback {
                text: label,
                data: Callback::SetGroup(g.id).encode(),
            }]
        })
        .collect();
    state.bot.send_message(chat_id, &text, Some(kb)).await?;
    Ok(())
}

/// Handles `g:{id}`; returns the callback toast text.
pub async fn set_group(
    state: &AppState,
    user: &User,
    (chat_id, message_id): (i64, i64),
    group_id: i64,
) -> anyhow::Result<Option<String>> {
    match users::set_active_group(&state.pool, user.id, group_id).await {
        Ok(()) => {}
        Err(AppError::NotFound) => return Ok(Some(Text::GroupNotFound.get(user.language).into())),
        Err(e) => return Err(app_err(e)),
    }
    let all = groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?;
    let name = all
        .into_iter()
        .find(|g| g.id == group_id)
        .map(|g| g.name)
        .unwrap_or_default();
    state
        .bot
        .edit_message(
            chat_id,
            message_id,
            &bot::group_switched(user.language, &name),
            None,
        )
        .await?;
    Ok(Some(Text::GroupSwitched.get(user.language).into()))
}

/// `/gajian`: show or set the monthly period start day (31 = end of month).
/// `akhir`/`akhir bulan`/`end`/`end of month` all mean the end of the month.
pub async fn gajian(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    let lang = user.language;
    let today = period::today_in(&user.timezone, (state.clock)());
    let label = |day: i16| {
        let (from, to) = period::range(Period::Month, today, u32::try_from(day).unwrap_or(1));
        range_label(lang, from, to)
    };
    let text = match arg.map(str::trim).filter(|a| !a.is_empty()) {
        None => bot::payday_show(lang, user.period_start_day, &label(user.period_start_day)),
        Some(a) => {
            let lower = a.to_lowercase();
            let day: Option<i16> = if matches!(
                lower.as_str(),
                "akhir" | "akhir bulan" | "end" | "end of month" | "end of the month"
            ) {
                Some(31)
            } else {
                lower.parse::<i16>().ok().filter(|d| (1..=31).contains(d))
            };
            match day {
                None => Text::PaydayInvalid.get(lang).to_string(),
                Some(day) => {
                    users::update_profile(
                        &state.pool,
                        &state.crypto,
                        user.id,
                        users::ProfilePatch {
                            period_start_day: Some(day),
                            ..Default::default()
                        },
                    )
                    .await
                    .map_err(app_err)?;
                    bot::payday_set(lang, day, &label(day))
                }
            }
        }
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

async fn save_language(state: &AppState, user: &User, lang: Lang) -> anyhow::Result<()> {
    users::update_profile(
        &state.pool,
        &state.crypto,
        user.id,
        users::ProfilePatch {
            language: Some(lang),
            ..Default::default()
        },
    )
    .await
    .map_err(app_err)?;
    Ok(())
}

/// `/bahasa` / `/language`: without (or with an unknown) argument shows the
/// current language and the picker; `/bahasa en` sets it directly.
pub async fn bahasa(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    let chosen = arg.and_then(|a| {
        let a = a.trim().to_lowercase();
        match a.as_str() {
            "indonesia" | "indonesian" | "bahasa indonesia" => Some(Lang::Id),
            "english" | "inggris" => Some(Lang::En),
            _ => Lang::from_tag_strict(&a),
        }
    });
    match chosen {
        Some(lang) => {
            save_language(state, user, lang).await?;
            state
                .bot
                .send_message(chat_id, Text::LanguageSet.get(lang), None)
                .await?;
        }
        None => {
            state
                .bot
                .send_message(
                    chat_id,
                    &bot::language_current(user.language),
                    Some(keyboards::language_picker()),
                )
                .await?;
        }
    }
    Ok(())
}

/// Handles `lg:{id|en}`; returns the callback toast text.
pub async fn set_lang(
    state: &AppState,
    user: &User,
    (chat_id, message_id): (i64, i64),
    lang: Lang,
) -> anyhow::Result<Option<String>> {
    save_language(state, user, lang).await?;
    let text = Text::LanguageSet.get(lang);
    state
        .bot
        .edit_message(chat_id, message_id, text, None)
        .await?;
    Ok(Some(text.to_string()))
}
