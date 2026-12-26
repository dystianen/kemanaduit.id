//! Budgets and scheduled messages on Telegram: `/budget`, `/pengingat`,
//! budget alerts after recording, and the daily reminder / weekly summary
//! scheduler.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Timelike, Utc, Weekday};
use chrono_tz::Tz;

use super::record::app_err;
use crate::{
    domain::{
        budgets::{self, BudgetAlert},
        categories, groups, insights,
        period::{self, Period},
        push_subscriptions, reminders, reports,
        transactions::TxView,
        types::TxKind,
        users::{self, User},
    },
    error::AppError,
    i18n::{
        self,
        bot::{self, Text},
        Lang,
    },
    parser::amount::parse_amount_token,
    push::Notification,
    state::AppState,
    util::format_rupiah,
};

/// Local hour (Monday) at which the weekly summary goes out.
pub const WEEKLY_HOUR: u32 = 8;

fn short_date(lang: Lang, d: NaiveDate) -> String {
    format!(
        "{:02} {}",
        d.day(),
        bot::month_short(lang, d.month0() as usize)
    )
}

fn range_label(lang: Lang, from: NaiveDate, to: NaiveDate) -> String {
    format!(
        "{} – {} {}",
        short_date(lang, from),
        short_date(lang, to),
        to.year()
    )
}

fn month_range(user: &User, today: NaiveDate) -> (NaiveDate, NaiveDate) {
    period::range(
        Period::Month,
        today,
        u32::try_from(user.period_start_day).unwrap_or(1),
    )
}

fn pct(spent: i64, budget: i64) -> i64 {
    if budget <= 0 {
        return 0;
    }
    i64::try_from((spent as i128) * 100 / (budget as i128)).unwrap_or(i64::MAX)
}

pub fn alert_text(lang: Lang, a: &BudgetAlert) -> String {
    bot::budget_alert(
        lang,
        &a.icon,
        &a.name,
        a.threshold,
        &format_rupiah(a.spent),
        &format_rupiah(a.budget),
    )
}

/// Budgets touched by freshly recorded transactions that just crossed a threshold. Only
/// spending dated in the current monthly period counts.
async fn budget_alert_items(
    state: &AppState,
    user: &User,
    gid: i64,
    txs: &[TxView],
) -> anyhow::Result<Vec<BudgetAlert>> {
    let today = period::today_in(&user.timezone, (state.clock)());
    let (from, to) = month_range(user, today);
    let mut seen = Vec::new();
    let mut alerts = Vec::new();
    for tx in txs {
        let Some(cat) = tx.category.as_ref() else {
            continue;
        };
        if tx.kind != TxKind::Expense
            || tx.occurred_on < from
            || tx.occurred_on > to
            || seen.contains(&cat.id)
        {
            continue;
        }
        seen.push(cat.id);
        if let Some(a) = budgets::check(&state.pool, gid, cat.id, from, to)
            .await
            .map_err(app_err)?
        {
            alerts.push(a);
        }
    }
    Ok(alerts)
}

/// Checks the budgets touched by freshly recorded transactions and returns
/// the alert lines (empty when nothing crossed a threshold).
pub async fn budget_alerts(
    state: &AppState,
    user: &User,
    gid: i64,
    txs: &[TxView],
) -> anyhow::Result<Vec<String>> {
    Ok(budget_alert_items(state, user, gid, txs)
        .await?
        .iter()
        .map(|a| alert_text(user.language, a))
        .collect())
}

/// Budget alert as a push notification; opens the budget's category in Summary.
fn budget_push(lang: Lang, a: &BudgetAlert) -> Notification {
    let (title, body) = i18n::push::budget(
        lang,
        &a.icon,
        &a.name,
        a.threshold,
        &format_rupiah(a.spent),
        &format_rupiah(a.budget),
    );
    Notification {
        title,
        body,
        url: "/dashboard/summary".to_string(),
        tag: format!("budget-{}", a.category_id),
    }
}

/// Which of Telegram / push to use for this user right now, per their `notify_via`.
async fn channels(state: &AppState, user: &User) -> (Option<i64>, bool) {
    let has_push = state.push.is_some()
        && push_subscriptions::has_any(&state.pool, user.id)
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(user_id = user.id, error = ?e, "push: subscription check failed");
                false
            });
    let (tg, push) = user
        .notify_via
        .channels(user.telegram_id.is_some(), has_push);
    (user.telegram_id.filter(|_| tg), push)
}

/// Sends budget alerts for a transaction recorded outside the bot (dashboard) to the
/// author's Telegram chat and/or devices with push on (see `notify_via`). Failures are logged,
/// never returned.
pub async fn alert_after_web_create(state: &AppState, user: &User, gid: i64, tx: &TxView) {
    let (chat, push_on) = channels(state, user).await;
    if chat.is_none() && !push_on {
        return;
    }
    let alerts = match budget_alert_items(state, user, gid, std::slice::from_ref(tx)).await {
        Ok(a) => a,
        Err(e) => {
            tracing::warn!(error = %e, "budget alert check failed");
            return;
        }
    };
    if alerts.is_empty() {
        return;
    }
    if let Some(chat_id) = chat {
        let lines: Vec<String> = alerts
            .iter()
            .map(|a| alert_text(user.language, a))
            .collect();
        if let Err(e) = state
            .bot
            .send_message(chat_id, &lines.join("\n"), None)
            .await
        {
            tracing::warn!(error = %e, "budget alert send failed");
        }
    }
    if let Some(push) = state.push.as_ref().filter(|_| push_on) {
        for a in &alerts {
            push_subscriptions::send_to_user(
                &state.pool,
                push.sender.as_ref(),
                user.id,
                &budget_push(user.language, a),
            )
            .await;
        }
    }
}

async fn active_group_name(state: &AppState, user: &User) -> anyhow::Result<String> {
    Ok(groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?
        .into_iter()
        .find(|g| g.id == user.active_group_id)
        .map(|g| g.name)
        .unwrap_or_default())
}

/// Budget list of the active group for the current monthly period.
pub async fn budget_list_text(state: &AppState, user: &User) -> anyhow::Result<String> {
    let lang = user.language;
    let today = period::today_in(&user.timezone, (state.clock)());
    let (from, to) = month_range(user, today);
    let list = budgets::status(&state.pool, user.active_group_id, from, to)
        .await
        .map_err(app_err)?;
    if list.is_empty() {
        return Ok(Text::NoBudgets.get(lang).to_string());
    }
    let name = active_group_name(state, user).await?;
    let mut text = bot::budgets_title(lang, &name, &range_label(lang, from, to));
    text.push('\n');
    for b in &list {
        let left = (b.spent < b.budget).then(|| format_rupiah(b.budget - b.spent));
        text.push('\n');
        text.push_str(&bot::budget_line(
            lang,
            &b.icon,
            &b.name,
            &format_rupiah(b.spent),
            &format_rupiah(b.budget),
            pct(b.spent, b.budget),
            left.as_deref(),
        ));
    }
    Ok(text)
}

/// `/budget` lists budgets; `/budget <category> <amount|off>` sets or clears one.
pub async fn budget_command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    let text = match arg.map(str::trim).filter(|a| !a.is_empty()) {
        None => budget_list_text(state, user).await?,
        Some(a) => set_budget_from_text(state, user, a).await?,
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

async fn set_budget_from_text(state: &AppState, user: &User, arg: &str) -> anyhow::Result<String> {
    let lang = user.language;
    let Some((name, value)) = arg.rsplit_once(char::is_whitespace) else {
        return Ok(Text::BudgetUsage.get(lang).to_string());
    };
    let name = name.trim();
    let value = value.trim().to_lowercase();
    let amount = match value.as_str() {
        "off" | "hapus" | "0" | "-" | "none" | "remove" => None,
        v => match parse_amount_token(v) {
            Some(a) => Some(a),
            None => return Ok(Text::BudgetUsage.get(lang).to_string()),
        },
    };
    let gid = user.active_group_id;
    let cats = categories::list(&state.pool, gid).await.map_err(app_err)?;
    let wanted = name.to_lowercase();
    let Some(cat) = cats.iter().find(|c| c.name.to_lowercase() == wanted) else {
        return Ok(bot::budget_category_not_found(lang, name));
    };
    if cat.kind != TxKind::Expense {
        return Ok(Text::BudgetNotExpense.get(lang).to_string());
    }
    match budgets::set(&state.pool, gid, cat.id, amount).await {
        Ok(c) => Ok(match c.monthly_budget {
            Some(a) => bot::budget_set(lang, &c.name, &format_rupiah(a)),
            None => bot::budget_cleared(lang, &c.name),
        }),
        Err(AppError::Validation(msg)) => Ok(msg.render(lang)),
        Err(e) => Err(app_err(e)),
    }
}

/// `/pengingat`: show settings, or `on`/`off`/`<hour>`/`mingguan on|off`.
pub async fn reminder_command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
) -> anyhow::Result<()> {
    let lang = user.language;
    let mut patch = users::ProfilePatch::default();
    if let Some(a) = arg
        .map(|a| a.trim().to_lowercase())
        .filter(|a| !a.is_empty())
    {
        let words: Vec<&str> = a.split_whitespace().collect();
        let on = |w: &str| matches!(w, "on" | "nyala" | "aktif" | "ya");
        let off = |w: &str| matches!(w, "off" | "mati" | "nonaktif" | "tidak");
        match words.as_slice() {
            [w] if on(w) => patch.reminder_enabled = Some(true),
            [w] if off(w) => patch.reminder_enabled = Some(false),
            ["mingguan" | "weekly", w] if on(w) => patch.weekly_summary = Some(true),
            ["mingguan" | "weekly", w] if off(w) => patch.weekly_summary = Some(false),
            [w] => {
                let hour = w
                    .split(':')
                    .next()
                    .and_then(|h| h.parse::<i16>().ok())
                    .filter(|h| (0..=23).contains(h));
                match hour {
                    Some(h) => {
                        patch.reminder_hour = Some(h);
                        patch.reminder_enabled = Some(true);
                    }
                    None => {
                        state
                            .bot
                            .send_message(chat_id, Text::ReminderInvalid.get(lang), None)
                            .await?;
                        return Ok(());
                    }
                }
            }
            _ => {
                state
                    .bot
                    .send_message(chat_id, Text::ReminderInvalid.get(lang), None)
                    .await?;
                return Ok(());
            }
        }
    }
    let user = users::update_profile(&state.pool, &state.crypto, user.id, patch)
        .await
        .map_err(app_err)?;
    let text = bot::reminder_status(
        lang,
        user.reminder_enabled,
        user.reminder_hour,
        user.weekly_summary,
    );
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

/// What one scheduler pass sent.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TickStats {
    pub reminders: u32,
    pub weekly: u32,
    pub insights: u32,
}

/// One scheduler pass at `now`: sends due daily reminders and weekly
/// summaries. Each user is handled independently; one failure does not stop
/// the others.
pub async fn tick(state: &AppState, now: DateTime<Utc>) -> anyhow::Result<TickStats> {
    let mut stats = TickStats::default();
    let ids = reminders::candidates(&state.pool).await.map_err(app_err)?;
    for id in ids {
        let user = match users::get(&state.pool, &state.crypto, id).await {
            Ok(u) => u,
            Err(e) => {
                tracing::warn!(user_id = id, error = ?e, "scheduler: load user failed");
                continue;
            }
        };
        match tick_user(state, &user, now).await {
            Ok(s) => {
                stats.reminders += s.reminders;
                stats.weekly += s.weekly;
                stats.insights += s.insights;
            }
            Err(e) => tracing::warn!(user_id = id, error = %e, "scheduler: user failed"),
        }
    }
    Ok(stats)
}

async fn tick_user(state: &AppState, user: &User, now: DateTime<Utc>) -> anyhow::Result<TickStats> {
    let mut stats = TickStats::default();
    let chat = user.telegram_id;
    let tz: Tz = user.timezone.parse().unwrap_or(chrono_tz::Asia::Jakarta);
    let local = now.with_timezone(&tz);
    let today = local.date_naive();
    let hour = local.hour();

    // Weekly summary and period insights are Telegram-only (too long for a notification).
    if let Some(chat_id) = chat.filter(|_| user.weekly_summary) {
        if today.weekday() == Weekday::Mon
            && hour == WEEKLY_HOUR
            && reminders::claim_weekly(&state.pool, user.id, today)
                .await
                .map_err(app_err)?
        {
            if let Some(mut text) = weekly_summary_text(state, user, today).await? {
                if let Ok(s) =
                    crate::domain::challenges::state(&state.pool, user, user.active_group_id, now)
                        .await
                {
                    text.push_str(&crate::i18n::challenges::weekly_footer(user.language, &s));
                }
                send_logged(state, chat_id, &text).await;
                stats.weekly += 1;
            }
        }

        // First day of a new monthly period: insights of the one that just ended.
        let start_day = u32::try_from(user.period_start_day).unwrap_or(1);
        if hour == WEEKLY_HOUR
            && period::range(Period::Month, today, start_day).0 == today
            && reminders::claim_insight(&state.pool, user.id, today)
                .await
                .map_err(app_err)?
        {
            let (from, to) = period::range(Period::Month, today - Duration::days(1), start_day);
            if let Some(text) = insight_text(state, user, from, to, true).await? {
                send_logged(state, chat_id, &text).await;
                stats.insights += 1;
            }
        }
    }

    if user.reminder_enabled
        && i16::try_from(hour).ok() == Some(user.reminder_hour)
        && reminders::claim_reminder(&state.pool, user.id, today)
            .await
            .map_err(app_err)?
        && !reminders::recorded_on(&state.pool, user.id, today)
            .await
            .map_err(app_err)?
    {
        let streak = crate::domain::progress::streak(&state.pool, user, now)
            .await
            .unwrap_or(0);
        let (chat, push_on) = channels(state, user).await;
        if let Some(chat_id) = chat {
            let mut text = String::new();
            if streak > 0 {
                text.push_str(&crate::i18n::progress::reminder_streak(
                    user.language,
                    streak,
                ));
            }
            text.push_str(Text::ReminderNudge.get(user.language));
            send_logged(state, chat_id, &text).await;
        }
        if let Some(push) = state.push.as_ref().filter(|_| push_on) {
            let (title, body) = i18n::push::reminder(user.language, streak);
            let n = Notification {
                title,
                body,
                url: "/dashboard/transactions?new=1".to_string(),
                tag: "daily-reminder".to_string(),
            };
            push_subscriptions::send_to_user(&state.pool, push.sender.as_ref(), user.id, &n).await;
        }
        stats.reminders += 1;
    }
    Ok(stats)
}

/// A blocked bot or a deleted chat must not stop the scheduler.
async fn send_logged(state: &AppState, chat_id: i64, text: &str) {
    if let Err(e) = state.bot.send_message(chat_id, text, None).await {
        tracing::warn!(error = %e, "scheduler: send failed");
    }
}

/// Summary of the week before `today` (Monday–Sunday) for the active group.
/// `None` when nothing was recorded in that week.
pub async fn weekly_summary_text(
    state: &AppState,
    user: &User,
    today: NaiveDate,
) -> anyhow::Result<Option<String>> {
    let lang = user.language;
    let gid = user.active_group_id;
    let this_monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let from = this_monday - Duration::days(7);
    let to = this_monday - Duration::days(1);
    let totals = reports::totals(&state.pool, gid, from, to)
        .await
        .map_err(app_err)?;
    if totals.income == 0 && totals.expense == 0 {
        return Ok(None);
    }
    let before = reports::totals(
        &state.pool,
        gid,
        from - Duration::days(7),
        from - Duration::days(1),
    )
    .await
    .map_err(app_err)?;
    let mut text = bot::weekly_title(lang, &range_label(lang, from, to));
    text.push_str(&format!(
        "\n\n{}: {}\n{}: {}\n{}: {}",
        Text::Income.get(lang),
        format_rupiah(totals.income),
        Text::Expense.get(lang),
        format_rupiah(totals.expense),
        Text::Net.get(lang),
        super::format::signed_rupiah(totals.net),
    ));
    if before.expense > 0 {
        let change =
            (totals.expense as i128 - before.expense as i128) * 100 / before.expense as i128;
        text.push_str("\n\n");
        text.push_str(&bot::weekly_change(
            lang,
            i64::try_from(change).unwrap_or(0),
        ));
    }
    let cats = reports::by_category(&state.pool, gid, TxKind::Expense, from, to)
        .await
        .map_err(app_err)?;
    if !cats.is_empty() {
        text.push_str("\n\n");
        text.push_str(Text::WeeklyTopExpenses.get(lang));
        for (i, c) in cats.iter().take(3).enumerate() {
            text.push_str(&format!(
                "\n{}. {} {}: {}",
                i + 1,
                c.icon,
                c.name,
                format_rupiah(c.total)
            ));
        }
    }
    let budgets = budget_list_text(state, user).await?;
    if budgets != Text::NoBudgets.get(lang) {
        text.push_str("\n\n");
        text.push_str(&budgets);
    }
    Ok(Some(text))
}

/// Insights of the active group for `from..=to`; `None` when nothing was spent.
pub async fn insight_text(
    state: &AppState,
    user: &User,
    from: NaiveDate,
    to: NaiveDate,
    finished: bool,
) -> anyhow::Result<Option<String>> {
    let start_day = u32::try_from(user.period_start_day).unwrap_or(1);
    let x = insights::compute(&state.pool, user.active_group_id, from, to, start_day)
        .await
        .map_err(app_err)?;
    if x.expense == 0 && x.income == 0 {
        return Ok(None);
    }
    let group = active_group_name(state, user).await?;
    Ok(Some(i18n::insights::render(
        user.language,
        &group,
        &x,
        finished,
    )))
}

/// `/insight` (this period so far) or `/insight lalu` (the last full period).
pub async fn insight_command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    today: NaiveDate,
) -> anyhow::Result<()> {
    groups::require_member(&state.pool, user.active_group_id, user.id)
        .await
        .map_err(app_err)?;
    let last = arg.is_some_and(|a| {
        matches!(
            a.trim().to_lowercase().as_str(),
            "lalu" | "kemarin" | "last" | "previous" | "prev" | "bulan lalu" | "last month"
        )
    });
    let start_day = u32::try_from(user.period_start_day).unwrap_or(1);
    let (from, to, finished) = if last {
        let (cur, _) = period::range(Period::Month, today, start_day);
        let (f, t) = period::range(Period::Month, cur - Duration::days(1), start_day);
        (f, t, true)
    } else {
        let (f, _) = period::range(Period::Month, today, start_day);
        (f, today, false)
    };
    let text = match insight_text(state, user, from, to, finished).await? {
        Some(t) => t,
        None => match user.language {
            Lang::Id => "Belum ada transaksi di periode itu, jadi belum ada insight.".to_string(),
            Lang::En => "No transactions in that period yet, so no insights.".to_string(),
        },
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

/// Runs [`tick`] every minute, forever.
pub async fn run(state: AppState) {
    let mut every_minute = tokio::time::interval(std::time::Duration::from_secs(60));
    every_minute.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        every_minute.tick().await;
        let now = (state.clock)();
        match tick(&state, now).await {
            Ok(s) if s != TickStats::default() => tracing::info!(?s, "scheduler sent messages"),
            Ok(_) => {}
            Err(e) => tracing::warn!("scheduler tick failed: {e:?}"),
        }
    }
}
