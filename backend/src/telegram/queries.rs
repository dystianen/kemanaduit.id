//! Read/maintenance bot commands: /saldo, /hari, /minggu, /bulan, /undo,
//! /hapus, /edit, /grup and the `g:` callback.
use chrono::{Datelike, NaiveDate};

use super::{callbacks::Callback, client::InlineButton, format, record::app_err};
use crate::{
    domain::{
        groups,
        period::{self, Period},
        reports,
        transactions::{self, TxPatch, TxView},
        types::TxKind,
        users::{self, User},
        wallets,
    },
    error::{AppError, AppResult},
    parser::amount::extract_amount,
    state::AppState,
    util::format_rupiah,
};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

fn short_date(d: NaiveDate) -> String {
    format!("{:02} {}", d.day(), MONTHS[d.month0() as usize])
}

fn date_label(from: NaiveDate, to: NaiveDate) -> String {
    if from == to {
        short_date(from)
    } else {
        format!("{}–{}", short_date(from), short_date(to))
    }
}

/// Range label with the year, e.g. `25 Nov – 24 Des 2026`.
fn range_label(from: NaiveDate, to: NaiveDate) -> String {
    format!("{} – {} {}", short_date(from), short_date(to), to.year())
}

fn clean_id(raw: &str) -> &str {
    raw.trim().trim_start_matches('#')
}

fn not_found(id: &str) -> String {
    format::not_found(id)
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
    let mut lines = vec![format!("👛 Saldo kantong ({name})"), String::new()];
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
    let title = match p {
        Period::Day => "hari ini",
        Period::Week => "minggu ini",
        Period::Month | Period::Year => "bulan ini",
    };
    let mut text = format!("📊 Ringkasan {title}\n{}\n\n", date_label(from, to));
    if totals.income == 0 && totals.expense == 0 {
        text.push_str("Belum ada transaksi di periode ini.");
        state.bot.send_message(chat_id, &text, None).await?;
        return Ok(());
    }
    text.push_str(&format!(
        "Pemasukan: {}\nPengeluaran: {}\nSelisih: {}",
        format_rupiah(totals.income),
        format_rupiah(totals.expense),
        format::signed_rupiah(totals.net),
    ));
    if !cats.is_empty() {
        text.push_str("\n\nPengeluaran terbesar");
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
    let text = match transactions::latest_by_user(&state.pool, &state.crypto, gid, user.id)
        .await
        .map_err(app_err)?
    {
        None => "Belum ada transaksi yang bisa dibatalkan.".to_string(),
        Some(tx) => match transactions::delete(&state.pool, gid, tx.id).await {
            Ok(()) => format!(
                "↩️ Transaksi terakhir dibatalkan\n{}",
                format::compact_line(&tx)
            ),
            Err(AppError::NotFound) => "Belum ada transaksi yang bisa dibatalkan.".to_string(),
            Err(e) => return Err(app_err(e)),
        },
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
    let text = match find_tx(state, user, raw_id).await? {
        None => not_found(clean_id(raw_id)),
        Some(tx) => match transactions::delete(&state.pool, gid, tx.id).await {
            Ok(()) => format!("🗑 Transaksi dihapus\n{}", format::compact_line(&tx)),
            Err(AppError::NotFound) => not_found(clean_id(raw_id)),
            Err(e) => return Err(app_err(e)),
        },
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
    let text = match find_tx(state, user, raw_id).await? {
        None => not_found(id),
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
                    "✏️ Transaksi diperbarui\n{}",
                    format::compact_line(&updated)
                ),
                Err(AppError::NotFound) => not_found(id),
                Err(AppError::Validation(msg)) => msg,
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
    let text = format!("Kamu sedang mencatat di grup: {active}\nPilih grup tujuan:");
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
        Err(AppError::NotFound) => return Ok(Some("Grup tidak ditemukan".into())),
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
            &format!("✅ Sekarang mencatat di grup {name}"),
            None,
        )
        .await?;
    Ok(Some("Grup diganti".into()))
}

/// `/gajian`: show or set the monthly period start day (31 = end of month).
pub async fn gajian(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    const INVALID: &str = "Tanggal harus 1–31, atau tulis: /gajian akhir";
    let today = period::today_in(&user.timezone, (state.clock)());
    let label = |day: i16| {
        let (from, to) = period::range(Period::Month, today, u32::try_from(day).unwrap_or(1));
        range_label(from, to)
    };
    let text = match arg.map(str::trim).filter(|a| !a.is_empty()) {
        None => {
            let day = user.period_start_day;
            let when = if day == 31 {
                "akhir bulan".to_string()
            } else {
                format!("tanggal {day}")
            };
            format!(
                "📅 Siklus bulananmu mulai {when}\nPeriode berjalan: {}\n\nUbah dengan: /gajian 25 atau /gajian akhir",
                label(day)
            )
        }
        Some(a) => {
            let lower = a.to_lowercase();
            let day: Option<i16> = if lower == "akhir" || lower == "akhir bulan" {
                Some(31)
            } else {
                lower.parse::<i16>().ok().filter(|d| (1..=31).contains(d))
            };
            match day {
                None => INVALID.to_string(),
                Some(day) => {
                    users::update_profile(
                        &state.pool,
                        &state.crypto,
                        user.id,
                        users::ProfilePatch {
                            display_name: None,
                            timezone: None,
                            period_start_day: Some(day),
                        },
                    )
                    .await
                    .map_err(app_err)?;
                    let when = if day == 31 {
                        "akhir bulan".to_string()
                    } else {
                        format!("tanggal {day}")
                    };
                    format!(
                        "✅ Siklus bulanan sekarang mulai {when}.\nPeriode berjalan: {}",
                        label(day)
                    )
                }
            }
        }
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}
