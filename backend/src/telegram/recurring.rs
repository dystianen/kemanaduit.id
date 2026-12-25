//! Recurring transactions on Telegram: the `/rutin` command, the scheduler
//! pass that records due items (or announces them with a button), and the
//! "record" button callback.

use chrono::{DateTime, Duration, NaiveDate, Timelike, Utc};
use chrono_tz::Tz;

use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
    record::app_err,
};
use crate::{
    domain::{
        categories, groups,
        recurring::{self, Recurring, RecurringInput, MAX_CATCH_UP},
        types::Frequency,
        users::{self, User},
        wallets,
    },
    error::AppError,
    i18n::recurring as txt,
    parser::{
        group_tag::squash,
        parse_message,
        recurring::{parse_installments, parse_schedule, Schedule},
        ParseContext, ParseOutcome,
    },
    state::AppState,
};

/// Local hour from which the scheduler records and sends messages.
pub const SCHEDULE_HOUR: u32 = 7;

async fn group_label(state: &AppState, user: &User, gid: i64) -> anyhow::Result<(String, bool)> {
    let all = groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?;
    Ok(all
        .into_iter()
        .find(|g| g.id == gid)
        .map(|g| (g.name, g.is_personal))
        .unwrap_or_default())
}

/// `/rutin` (list), `/rutin hapus NAMA`, `/rutin ITEM NOMINAL JADWAL` (add).
pub async fn command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    today: NaiveDate,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    groups::require_member(&state.pool, gid, user.id)
        .await
        .map_err(app_err)?;
    let arg = arg.map(str::trim).unwrap_or_default();
    let text = if arg.is_empty() {
        let (name, _) = group_label(state, user, gid).await?;
        let items = recurring::list(&state.pool, gid).await.map_err(app_err)?;
        txt::list(lang, &name, &items)
    } else if let Some(name) = delete_target(arg) {
        delete_by_name(state, user, gid, name).await?
    } else {
        add(state, user, gid, arg, today).await?
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

fn delete_target(arg: &str) -> Option<&str> {
    let (head, rest) = arg.split_once(char::is_whitespace)?;
    matches!(
        head.to_lowercase().as_str(),
        "hapus" | "delete" | "remove" | "stop"
    )
    .then(|| rest.trim())
    .filter(|r| !r.is_empty())
}

async fn delete_by_name(
    state: &AppState,
    user: &User,
    gid: i64,
    name: &str,
) -> anyhow::Result<String> {
    let lang = user.language;
    let items = recurring::list(&state.pool, gid).await.map_err(app_err)?;
    let want = squash(name);
    let exact: Vec<&Recurring> = items.iter().filter(|r| squash(&r.note) == want).collect();
    let hits: Vec<&Recurring> = if exact.is_empty() {
        items
            .iter()
            .filter(|r| squash(&r.note).contains(&want))
            .collect()
    } else {
        exact
    };
    Ok(match hits.as_slice() {
        [r] => {
            recurring::delete(&state.pool, gid, r.id)
                .await
                .map_err(app_err)?;
            txt::deleted(lang, r)
        }
        [] => txt::no_match(lang, name),
        _ => txt::many_match(lang, name),
    })
}

async fn add(
    state: &AppState,
    user: &User,
    gid: i64,
    arg: &str,
    today: NaiveDate,
) -> anyhow::Result<String> {
    let lang = user.language;
    let (schedule, rest) = parse_schedule(arg);
    let (plan, rest) = parse_installments(&rest);
    let cats = categories::refs(&state.pool, gid).await.map_err(app_err)?;
    let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
    let ctx = ParseContext {
        categories: &cats,
        wallets: &wals,
    };
    let parsed = parse_message(&rest, &ctx)
        .into_iter()
        .find_map(|o| match o {
            ParseOutcome::Parsed(p) => Some(p),
            ParseOutcome::NoAmount { .. } => None,
        });
    let Some(p) = parsed else {
        return Ok(txt::no_amount(lang));
    };
    let (frequency, next_on) = match schedule.unwrap_or(Schedule::Monthly(
        i16::try_from(chrono::Datelike::day(&today)).unwrap_or(1),
    )) {
        Schedule::Monthly(day) => (
            Frequency::Monthly,
            recurring::next_monthly_after(day, today),
        ),
        Schedule::Weekly(wd) => (Frequency::Weekly, recurring::next_weekday_after(wd, today)),
    };
    let input = RecurringInput {
        kind: p.kind,
        amount: p.amount,
        note: p.note,
        category_id: p.category_id,
        wallet_id: p.wallet_id,
        frequency,
        next_on,
        // Installments are paid by hand: remind with a "paid" button.
        auto_record: plan.is_none(),
        remind_before: 1,
        active: true,
        installments: plan.map(|p| p.total),
        installments_before: plan.map_or(0, |p| p.before),
    };
    // A month-end schedule keeps day 31 even when the first date is clamped.
    let created = recurring::create(&state.pool, gid, user.id, input)
        .await
        .map_err(app_err)?;
    let created = if schedule == Some(Schedule::Monthly(31)) && created.day != 31 {
        fix_month_end(state, gid, created).await?
    } else {
        created
    };
    Ok(txt::added(lang, &created))
}

async fn fix_month_end(state: &AppState, gid: i64, r: Recurring) -> anyhow::Result<Recurring> {
    sqlx::query("UPDATE recurring SET day = 31 WHERE id = $1")
        .bind(r.id)
        .execute(&state.pool)
        .await?;
    recurring::get(&state.pool, gid, r.id)
        .await
        .map_err(app_err)
}

fn record_button(lang: crate::i18n::Lang, id: i64, on: NaiveDate) -> Keyboard {
    vec![vec![InlineButton::Callback {
        text: txt::btn_record(lang).into(),
        data: Callback::RecurringRecord(id, ymd(on)).encode(),
    }]]
}

fn ymd(d: NaiveDate) -> i64 {
    use chrono::Datelike;
    i64::from(d.year()) * 10_000 + i64::from(d.month()) * 100 + i64::from(d.day())
}

fn from_ymd(v: i64) -> Option<NaiveDate> {
    let y = i32::try_from(v / 10_000).ok()?;
    let m = u32::try_from(v / 100 % 100).ok()?;
    let d = u32::try_from(v % 100).ok()?;
    NaiveDate::from_ymd_opt(y, m, d)
}

/// What one scheduler pass did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TickStats {
    pub recorded: u32,
    pub announced: u32,
    pub heads_up: u32,
}

/// One scheduler pass: records due automatic items, announces due manual
/// ones, and sends heads-ups. Times follow the creator's timezone.
pub async fn tick(state: &AppState, now: DateTime<Utc>) -> anyhow::Result<TickStats> {
    let mut stats = TickStats::default();
    // Generous bound; each item is checked against its creator's local date.
    let until = now.date_naive() + Duration::days(9);
    let items = recurring::scheduler_candidates(&state.pool, until)
        .await
        .map_err(app_err)?;
    for (id, gid, creator) in items {
        if let Err(e) = tick_one(state, now, id, gid, creator, &mut stats).await {
            tracing::warn!(recurring_id = id, error = %e, "recurring: item failed");
        }
    }
    Ok(stats)
}

async fn tick_one(
    state: &AppState,
    now: DateTime<Utc>,
    id: i64,
    gid: i64,
    creator: i64,
    stats: &mut TickStats,
) -> anyhow::Result<()> {
    let user = users::get(&state.pool, &state.crypto, creator)
        .await
        .map_err(app_err)?;
    match groups::require_member(&state.pool, gid, user.id).await {
        Ok(_) => {}
        // The creator left the group: nothing is recorded in their name.
        Err(AppError::NotFound) => return Ok(()),
        Err(e) => return Err(app_err(e)),
    }
    let tz: Tz = user.timezone.parse().unwrap_or(chrono_tz::Asia::Jakarta);
    let local = now.with_timezone(&tz);
    if local.hour() < SCHEDULE_HOUR {
        return Ok(());
    }
    let today = local.date_naive();
    let lang = user.language;
    let (group_name, personal) = group_label(state, &user, gid).await?;
    let group = (!personal).then_some(group_name.as_str());
    let mut r = recurring::get(&state.pool, gid, id)
        .await
        .map_err(app_err)?;

    let mut n = 0;
    while r.active && r.auto_record && r.next_on <= today && n < MAX_CATCH_UP {
        n += 1;
        let tx = recurring::settle(&state.pool, &state.crypto, gid, &r, r.next_on, user.id)
            .await
            .map_err(app_err)?;
        if tx.is_some() {
            stats.recorded += 1;
            send(state, &user, &txt::recorded_auto(lang, &r, group), None).await;
        }
        r = recurring::get(&state.pool, gid, id)
            .await
            .map_err(app_err)?;
    }
    // A manual bill stays due (and listed on the web) until it is paid or
    // skipped; it is announced once.
    if r.active
        && !r.auto_record
        && r.next_on <= today
        && recurring::claim_announcement(&state.pool, r.id, r.next_on)
            .await
            .map_err(app_err)?
    {
        stats.announced += 1;
        let kb = record_button(lang, r.id, r.next_on);
        send(state, &user, &txt::due_today(lang, &r, group), Some(kb)).await;
    }

    let days = (r.next_on - today).num_days();
    if r.active
        && r.remind_before > 0
        && days >= 1
        && days <= i64::from(r.remind_before)
        && recurring::claim_heads_up(&state.pool, r.id, r.next_on)
            .await
            .map_err(app_err)?
    {
        stats.heads_up += 1;
        send(state, &user, &txt::heads_up(lang, &r, days, group), None).await;
    }
    Ok(())
}

/// A blocked bot or a web-only account must not stop the scheduler.
async fn send(state: &AppState, user: &User, text: &str, kb: Option<Keyboard>) {
    let Some(chat_id) = user.telegram_id else {
        return;
    };
    if let Err(e) = state.bot.send_message(chat_id, text, kb).await {
        tracing::warn!(error = %e, "recurring: send failed");
    }
}

/// The "✅ Catat" button of a due manual item.
pub async fn handle_record(
    state: &AppState,
    user: &User,
    (chat_id, message_id): (i64, i64),
    id: i64,
    on: i64,
) -> anyhow::Result<Option<String>> {
    let lang = user.language;
    let gone = || Ok(Some(txt::not_found(lang).to_string()));
    let (Some(gid), Some(date)) = (
        recurring::group_of(&state.pool, id)
            .await
            .map_err(app_err)?,
        from_ymd(on),
    ) else {
        return gone();
    };
    match groups::require_member(&state.pool, gid, user.id).await {
        Ok(_) => {}
        Err(AppError::NotFound) => return gone(),
        Err(e) => return Err(app_err(e)),
    }
    let r = recurring::get(&state.pool, gid, id)
        .await
        .map_err(app_err)?;
    // Already paid (or skipped) on the web: the schedule has moved on.
    if !r.active || r.next_on != date {
        return Ok(Some(txt::already_recorded(lang).into()));
    }
    let tx = recurring::settle(&state.pool, &state.crypto, gid, &r, date, user.id)
        .await
        .map_err(app_err)?;
    if tx.is_none() {
        return Ok(Some(txt::already_recorded(lang).into()));
    }
    let mut text = txt::recorded_manual(lang, &r, date);
    let action = crate::domain::progress::Action::Bill {
        recurring_id: r.id,
        due: date,
    };
    if let Some(rw) =
        crate::domain::progress::reward_logged(&state.pool, user, action, (state.clock)()).await
    {
        text.push_str(&crate::i18n::progress::reward_line(lang, &rw));
    }
    state
        .bot
        .edit_message(chat_id, message_id, &text, None)
        .await?;
    Ok(None)
}

/// Runs [`tick`] every minute, forever (also without Telegram: automatic
/// items must be recorded either way).
pub async fn run(state: AppState) {
    let mut every_minute = tokio::time::interval(std::time::Duration::from_secs(60));
    every_minute.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        every_minute.tick().await;
        let now = (state.clock)();
        match tick(&state, now).await {
            Ok(s) if s != TickStats::default() => tracing::info!(?s, "recurring pass"),
            Ok(_) => {}
            Err(e) => tracing::warn!("recurring pass failed: {e:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ymd_round_trip() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        assert_eq!(ymd(d), 20261225);
        assert_eq!(from_ymd(20261225), Some(d));
        assert_eq!(from_ymd(20261332), None);
    }
}
