//! Savings goals and debts on Telegram: `/target`, `/nabung`, `/ambil`,
//! `/hutang`, `/piutang`, `/bayar` (plus English aliases).

use chrono::{Datelike, NaiveDate};

use super::record::app_err;
use crate::{
    domain::{
        debts::{self, Actor, DebtInput, PayInput},
        goals::{self, Goal, GoalInput, NewEntry},
        groups,
        period::today_in,
        types::{DebtDirection, GoalWalletMode, Source},
        users::User,
        wallets,
    },
    error::AppError,
    i18n::{bot, plans as txt, Lang},
    parser::{self, amount::parse_amount_token},
    state::AppState,
    util::format_rupiah,
};

fn date_label(lang: Lang, d: NaiveDate) -> String {
    format!(
        "{} {} {}",
        d.day(),
        bot::month_short(lang, d.month0() as usize),
        d.year()
    )
}

fn pct(part: i64, whole: i64) -> i64 {
    if whole <= 0 {
        return 0;
    }
    i64::try_from((part as i128) * 100 / (whole as i128)).unwrap_or(i64::MAX)
}

/// `"liburan bali 5jt buat tiket"` → `("liburan bali", Some(5_000_000), "buat tiket")`.
/// The first token that parses as an amount (not the first word) splits the text.
pub fn split_amount(arg: &str) -> (String, Option<i64>, String) {
    let tokens: Vec<&str> = arg.split_whitespace().collect();
    for (i, t) in tokens.iter().enumerate().skip(1) {
        if let Some(a) = parse_amount_token(t) {
            return (tokens[..i].join(" "), Some(a), tokens[i + 1..].join(" "));
        }
    }
    (tokens.join(" "), None, String::new())
}

async fn group_name(state: &AppState, user: &User) -> anyhow::Result<String> {
    Ok(groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?
        .into_iter()
        .find(|g| g.id == user.active_group_id)
        .map(|g| g.name)
        .unwrap_or_default())
}

async fn reply(state: &AppState, chat_id: i64, text: &str) -> anyhow::Result<()> {
    state.bot.send_message(chat_id, text, None).await?;
    Ok(())
}

fn goal_list_text(lang: Lang, group: &str, list: &[Goal]) -> String {
    if list.is_empty() {
        return txt::no_goals(lang);
    }
    let mut text = txt::goals_title(lang, group);
    text.push('\n');
    for g in list {
        text.push('\n');
        text.push_str(&txt::goal_line(
            lang,
            &g.icon,
            &g.name,
            &format_rupiah(g.saved_amount),
            &format_rupiah(g.target_amount),
            pct(g.saved_amount, g.target_amount),
            g.deadline.map(|d| date_label(lang, d)).as_deref(),
        ));
    }
    text
}

/// `/target`: list goals; `/target <name> <amount>` creates one or changes its target.
pub async fn target(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    let Some(arg) = arg.map(str::trim).filter(|a| !a.is_empty()) else {
        let list = goals::list(&state.pool, gid).await.map_err(app_err)?;
        let name = group_name(state, user).await?;
        return reply(state, chat_id, &goal_list_text(lang, &name, &list)).await;
    };
    let (name, amount, _) = split_amount(arg);
    let Some(amount) = amount else {
        return reply(state, chat_id, &txt::goal_usage(lang)).await;
    };
    let existing = goals::find_by_name(&state.pool, gid, &name)
        .await
        .map_err(app_err)?;
    let result = match &existing {
        Some(g) => {
            goals::update(
                &state.pool,
                gid,
                g.id,
                GoalInput {
                    name: g.name.clone(),
                    icon: Some(g.icon.clone()),
                    target_amount: amount,
                    deadline: g.deadline,
                    wallet_id: g.wallet.as_ref().map(|w| w.id),
                    wallet_mode: g.wallet_mode,
                },
            )
            .await
        }
        None => {
            goals::create(
                &state.pool,
                gid,
                user.id,
                GoalInput {
                    name: name.clone(),
                    icon: None,
                    target_amount: amount,
                    deadline: None,
                    wallet_id: None,
                    wallet_mode: None,
                },
            )
            .await
        }
    };
    let text = match result {
        Ok(g) if existing.is_some() => {
            txt::goal_target_changed(lang, &g.name, &format_rupiah(g.target_amount))
        }
        Ok(g) => txt::goal_created(lang, &g.name, &format_rupiah(g.target_amount)),
        Err(AppError::Validation(msg)) => msg.render(lang),
        Err(e) => return Err(app_err(e)),
    };
    reply(state, chat_id, &text).await
}

/// `/nabung` (`sign = 1`) and `/ambil` (`sign = -1`).
pub async fn deposit(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    sign: i64,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    let withdraw = sign < 0;
    let (name, amount, note) = split_amount(arg.unwrap_or(""));
    let (Some(amount), false) = (amount, name.is_empty()) else {
        // Without arguments, show the goals so the user sees the names.
        if arg.is_none() {
            let list = goals::list(&state.pool, gid).await.map_err(app_err)?;
            if list.is_empty() {
                return reply(state, chat_id, &txt::no_goals(lang)).await;
            }
        }
        return reply(state, chat_id, &txt::deposit_usage(lang, withdraw)).await;
    };
    let Some(goal) = goals::find_by_name(&state.pool, gid, &name)
        .await
        .map_err(app_err)?
    else {
        return reply(state, chat_id, &txt::goal_not_found(lang, &name)).await;
    };
    let was_reached = goal.saved_amount >= goal.target_amount;
    // Dedicated savings wallet: "/nabung liburan 500rb dari bca" picks the other wallet.
    let other_wallet_id = match goal.wallet_mode {
        Some(GoalWalletMode::Dedicated) => {
            let refs = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
            parser::wallet_in(&note, &refs)
        }
        _ => None,
    };
    let transfer_note = txt::savings_transfer_note(lang, &goal.name, withdraw);
    let entry = NewEntry {
        amount: amount * sign,
        note: &note,
        other_wallet_id,
        user_id: user.id,
        source: Source::Telegram,
        occurred_on: today_in(&user.timezone, (state.clock)()),
        transfer_note: &transfer_note,
    };
    let g = match goals::add_entry(&state.pool, &state.crypto, gid, goal.id, entry).await {
        Ok(g) => g,
        Err(AppError::Validation(msg)) => return reply(state, chat_id, &msg.render(lang)).await,
        Err(e) => return Err(app_err(e)),
    };
    let (saved, target) = (
        format_rupiah(g.saved_amount),
        format_rupiah(g.target_amount),
    );
    let p = pct(g.saved_amount, g.target_amount);
    let mut text = if withdraw {
        txt::withdrawn(lang, &format_rupiah(amount), &g.name, &saved, &target, p)
    } else {
        txt::deposited(lang, &format_rupiah(amount), &g.name, &saved, &target, p)
    };
    if !withdraw {
        let action = crate::domain::progress::Action::Saving { goal_id: g.id };
        if let Some(r) =
            crate::domain::progress::reward_logged(&state.pool, user, action, (state.clock)()).await
        {
            text.push_str(&crate::i18n::progress::reward_line(lang, &r));
        }
    }
    if !withdraw && !was_reached && g.saved_amount >= g.target_amount {
        text.push_str(&txt::goal_reached(lang, &g.name));
    }
    reply(state, chat_id, &text).await
}

async fn debt_list_text(state: &AppState, user: &User) -> anyhow::Result<String> {
    let lang = user.language;
    let gid = user.active_group_id;
    let open: Vec<_> = debts::list(&state.pool, gid)
        .await
        .map_err(app_err)?
        .into_iter()
        .filter(|d| !d.settled)
        .collect();
    if open.is_empty() {
        return Ok(txt::no_debts(lang));
    }
    let totals = debts::totals(&state.pool, gid).await.map_err(app_err)?;
    let mut text = txt::debts_title(lang, &group_name(state, user).await?);
    for (dir, header) in [
        (
            DebtDirection::Lent,
            txt::owed_to_you_header(lang, &format_rupiah(totals.owed_to_you)),
        ),
        (
            DebtDirection::Borrowed,
            txt::you_owe_header(lang, &format_rupiah(totals.you_owe)),
        ),
    ] {
        let items: Vec<_> = open.iter().filter(|d| d.direction == dir).collect();
        if items.is_empty() {
            continue;
        }
        text.push_str("\n\n");
        text.push_str(&header);
        for d in items {
            text.push('\n');
            text.push_str(&txt::debt_line(
                lang,
                &d.person,
                &format_rupiah(d.remaining),
                &d.note,
                d.due_on.map(|x| date_label(lang, x)).as_deref(),
            ));
        }
    }
    text.push_str("\n\n");
    text.push_str(&txt::debts_footer(lang));
    Ok(text)
}

/// `/hutang` lists; `/hutang <person> <amount> [note]` (I owe) and
/// `/piutang <person> <amount> [note]` (they owe me) record a debt.
pub async fn debt(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    direction: DebtDirection,
) -> anyhow::Result<()> {
    let lang = user.language;
    let lent = direction == DebtDirection::Lent;
    let Some(arg) = arg.map(str::trim).filter(|a| !a.is_empty()) else {
        let text = debt_list_text(state, user).await?;
        return reply(state, chat_id, &text).await;
    };
    let (person, amount, mut note) = split_amount(arg);
    let (Some(amount), false) = (amount, person.is_empty()) else {
        return reply(state, chat_id, &txt::debt_usage(lang, lent)).await;
    };
    let gid = user.active_group_id;
    // A wallet named in the note moves the money there too.
    let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
    let wallet = parser::wallet_in(&note, &wals).and_then(|id| wals.iter().find(|w| w.id == id));
    if let Some(w) = wallet {
        let n = note.trim().to_lowercase();
        if n == w.name.to_lowercase() || w.aliases.iter().any(|a| a.to_lowercase() == n) {
            note.clear();
        }
    }
    let d = match debts::create(
        &state.pool,
        &state.crypto,
        gid,
        &tg_actor(state, user),
        DebtInput {
            direction,
            person,
            amount,
            note,
            due_on: None,
            wallet_id: wallet.map(|w| w.id),
        },
    )
    .await
    {
        Ok(d) => d,
        Err(AppError::Validation(msg)) => return reply(state, chat_id, &msg.render(lang)).await,
        Err(e) => return Err(app_err(e)),
    };
    let total: i64 = debts::open_with(&state.pool, gid, &d.person)
        .await
        .map_err(app_err)?
        .iter()
        .filter(|x| x.direction == direction)
        .map(|x| x.remaining)
        .sum();
    let mut text = txt::debt_recorded(
        lang,
        lent,
        &d.person,
        &format_rupiah(amount),
        &format_rupiah(total),
    );
    if let Some(w) = &d.wallet {
        text = format!("{text}\n{}", txt::in_wallet(lang, &w.name));
    }
    reply(state, chat_id, &text).await
}

fn tg_actor(state: &AppState, user: &User) -> Actor {
    Actor {
        user_id: user.id,
        lang: user.language,
        source: Source::Telegram,
        today: today_in(&user.timezone, (state.clock)()),
    }
}

/// `/bayar <person> [amount] [wallet]`: pays open debts with that person, oldest first;
/// without an amount everything with them is settled. Each payment is recorded in the named
/// wallet, or the default wallet.
pub async fn pay(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    let (mut person, amount, note) = split_amount(arg.unwrap_or(""));
    if person.is_empty() {
        return reply(state, chat_id, &txt::pay_usage(lang)).await;
    }
    let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
    let mut wallet_id = parser::wallet_in(&note, &wals);
    let mut open = debts::open_with(&state.pool, gid, &person)
        .await
        .map_err(app_err)?;
    // `/bayar andi bca`: without an amount the wallet ends up in the name.
    if open.is_empty() && amount.is_none() {
        if let Some((name, last)) = person.rsplit_once(' ') {
            if let Some(w) = parser::wallet_in(last, &wals) {
                let found = debts::open_with(&state.pool, gid, name)
                    .await
                    .map_err(app_err)?;
                if !found.is_empty() {
                    open = found;
                    wallet_id = Some(w);
                    person = name.to_string();
                }
            }
        }
    }
    if open.is_empty() {
        return reply(state, chat_id, &txt::no_open_debt(lang, &person)).await;
    }
    let wallet_id = match wallet_id {
        Some(w) => w,
        None => wallets::default_id(&state.pool, gid)
            .await
            .map_err(app_err)?,
    };
    let name = open[0].person.clone();
    let total: i64 = open.iter().map(|d| d.remaining).sum();
    let amount = amount.unwrap_or(total);
    if amount > total {
        let text = txt::pay_too_much(lang, &name, &format_rupiah(total));
        return reply(state, chat_id, &text).await;
    }
    let actor = tg_actor(state, user);
    let mut left = amount;
    for d in &open {
        if left == 0 {
            break;
        }
        let part = left.min(d.remaining);
        let input = PayInput {
            amount: Some(part),
            paid_on: None,
            wallet_id: Some(wallet_id),
        };
        debts::pay(&state.pool, &state.crypto, gid, d.id, &actor, input)
            .await
            .map_err(app_err)?;
        left -= part;
    }
    let after = total - amount;
    let text = if after == 0 {
        txt::settled(lang, &name, &format_rupiah(amount))
    } else {
        txt::paid(lang, &name, &format_rupiah(amount), &format_rupiah(after))
    };
    let wallet = wals
        .iter()
        .find(|w| w.id == wallet_id)
        .map(|w| w.name.as_str());
    let text = match wallet {
        Some(w) => format!("{text}\n{}", txt::in_wallet(lang, w)),
        None => text,
    };
    reply(state, chat_id, &text).await
}

#[cfg(test)]
mod tests {
    use super::split_amount;

    #[test]
    fn splits_name_amount_note() {
        assert_eq!(
            split_amount("liburan bali 5jt buat tiket"),
            ("liburan bali".into(), Some(5_000_000), "buat tiket".into())
        );
        assert_eq!(
            split_amount("andi 100rb"),
            ("andi".into(), Some(100_000), String::new())
        );
        assert_eq!(split_amount("andi"), ("andi".into(), None, String::new()));
        // The first word is always part of the name.
        assert_eq!(split_amount("100rb"), ("100rb".into(), None, String::new()));
    }
}
