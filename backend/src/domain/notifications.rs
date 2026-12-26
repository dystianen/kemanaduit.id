//! The header bell: things that need the user's attention right now, computed from live data
//! (so a budget that dips back under its limit simply drops off). Only whether a notification has
//! been seen is stored, per user, in `notification_reads`.
//!
//! - a budget at 80% or over this monthly period
//! - a recurring transaction due within [`DUE_SOON_DAYS`], or a manual one that is overdue
//! - an open debt due within [`DUE_SOON_DAYS`] or overdue
//! - a savings goal past its deadline and not reached

use std::collections::HashSet;

use chrono::NaiveDate;
use serde::Serialize;
use sqlx::PgPool;

use super::{
    budgets::{self, BudgetStatus},
    debts::{self, Debt},
    goals::{self, Goal},
    period::{self, Period},
    recurring::{self, Recurring},
    types::{DebtDirection, TxKind},
};
use crate::{
    error::{AppError, AppResult},
    i18n::Msg,
};

/// How many days ahead a due date shows up.
pub const DUE_SOON_DAYS: i64 = 3;
/// Keys accepted by one mark-as-read call.
pub const MAX_READ_KEYS: usize = 200;
const MAX_KEY_LEN: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    BudgetWarn,
    BudgetOver,
    Recurring,
    Debt,
    Goal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notification {
    /// Stable id of this occurrence; a new period, threshold or due date makes a new one.
    pub key: String,
    pub kind: Kind,
    /// Overdue / over budget: shown in the danger colour.
    pub urgent: bool,
    pub icon: String,
    /// Category, recurring note, person or goal name.
    pub name: String,
    /// Spent (budget), the recurring amount, what is left of a debt, or what a goal still needs.
    pub amount: i64,
    /// Budget limit (budgets only).
    pub limit: Option<i64>,
    /// Days until the date; negative = that many days late.
    pub days: Option<i64>,
    /// Debts: "lent" (they owe you) or "borrowed" (you owe them).
    pub direction: Option<DebtDirection>,
    /// Recurring: income or expense, and whether it records itself.
    pub tx_kind: Option<TxKind>,
    pub auto: Option<bool>,
    pub read: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Feed {
    pub items: Vec<Notification>,
    pub unread: usize,
}

fn blank(key: String, kind: Kind, icon: &str, name: &str, amount: i64) -> Notification {
    Notification {
        key,
        kind,
        urgent: false,
        icon: icon.to_string(),
        name: name.to_string(),
        amount,
        limit: None,
        days: None,
        direction: None,
        tx_kind: None,
        auto: None,
        read: false,
    }
}

/// Builds the list from already-loaded data. Urgent first, then soonest.
pub fn build(
    today: NaiveDate,
    period_from: NaiveDate,
    budgets: &[BudgetStatus],
    recurring: &[Recurring],
    debts: &[Debt],
    goals: &[Goal],
) -> Vec<Notification> {
    let mut out = Vec::new();

    for b in budgets {
        let Some(threshold) = budgets::reached(b.spent, b.budget) else {
            continue;
        };
        let over = threshold >= 100;
        let kind = if over {
            Kind::BudgetOver
        } else {
            Kind::BudgetWarn
        };
        let mut n = blank(
            format!("budget:{}:{period_from}:{threshold}", b.category_id),
            kind,
            &b.icon,
            &b.name,
            b.spent,
        );
        n.urgent = over;
        n.limit = Some(b.budget);
        out.push(n);
    }

    for r in recurring.iter().filter(|r| r.active) {
        let days = (r.next_on - today).num_days();
        // Auto-recorded ones are caught up by the scheduler; they only get a heads-up.
        if days > DUE_SOON_DAYS || (days < 0 && r.auto_record) {
            continue;
        }
        let icon = r.category.as_ref().map_or("🔁", |c| c.icon.as_str());
        let mut n = blank(
            format!("recurring:{}:{}", r.id, r.next_on),
            Kind::Recurring,
            icon,
            &r.note,
            r.amount,
        );
        n.urgent = days < 0;
        n.days = Some(days);
        n.tx_kind = Some(r.kind);
        n.auto = Some(r.auto_record);
        out.push(n);
    }

    for d in debts.iter().filter(|d| !d.settled) {
        let Some(due) = d.due_on else { continue };
        let days = (due - today).num_days();
        if days > DUE_SOON_DAYS {
            continue;
        }
        let icon = match d.direction {
            DebtDirection::Lent => "🤝",
            DebtDirection::Borrowed => "💸",
        };
        let mut n = blank(
            format!("debt:{}:{due}", d.id),
            Kind::Debt,
            icon,
            &d.person,
            d.remaining,
        );
        n.urgent = days < 0;
        n.days = Some(days);
        n.direction = Some(d.direction);
        out.push(n);
    }

    for g in goals {
        let Some(deadline) = g.deadline else { continue };
        if deadline >= today || g.saved_amount >= g.target_amount {
            continue;
        }
        let mut n = blank(
            format!("goal:{}:{deadline}", g.id),
            Kind::Goal,
            &g.icon,
            &g.name,
            g.target_amount - g.saved_amount,
        );
        n.days = Some((deadline - today).num_days());
        out.push(n);
    }

    // Urgent first; then by date (budgets, which have none, before upcoming dates).
    out.sort_by_key(|n| (!n.urgent, n.days.unwrap_or(i64::MIN)));
    out
}

/// The bell's contents for one user in one group.
pub async fn feed(
    pool: &PgPool,
    gid: i64,
    user_id: i64,
    today: NaiveDate,
    period_start_day: u32,
) -> AppResult<Feed> {
    let (from, to) = period::range(Period::Month, today, period_start_day);
    let budget_rows = budgets::status(pool, gid, from, to).await?;
    let recurring_rows = recurring::list(pool, gid).await?;
    let debt_rows = debts::list(pool, gid).await?;
    let goal_rows = goals::list(pool, gid).await?;
    let mut items = build(
        today,
        from,
        &budget_rows,
        &recurring_rows,
        &debt_rows,
        &goal_rows,
    );

    let keys: Vec<String> = items.iter().map(|n| n.key.clone()).collect();
    let read: HashSet<String> = sqlx::query_scalar(
        "SELECT key FROM notification_reads WHERE user_id = $1 AND key = ANY($2)",
    )
    .bind(user_id)
    .bind(&keys)
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    for n in &mut items {
        n.read = read.contains(&n.key);
    }
    let unread = items.iter().filter(|n| !n.read).count();
    Ok(Feed { items, unread })
}

/// Marks notifications as seen. Unknown keys are harmless: they just never match.
pub async fn mark_read(pool: &PgPool, user_id: i64, keys: &[String]) -> AppResult<()> {
    if keys.len() > MAX_READ_KEYS || keys.iter().any(|k| k.is_empty() || k.len() > MAX_KEY_LEN) {
        return Err(AppError::Validation(Msg::InvalidBody));
    }
    sqlx::query(
        "INSERT INTO notification_reads (user_id, key) SELECT $1, unnest($2::text[]) \
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(keys)
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::Frequency;
    use chrono::{TimeZone, Utc};

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    fn budget(id: i64, budget: i64, spent: i64) -> BudgetStatus {
        BudgetStatus {
            category_id: id,
            name: format!("cat{id}"),
            icon: "🍜".into(),
            color: String::new(),
            budget,
            spent,
        }
    }

    fn rec(id: i64, next_on: &str, auto: bool, active: bool) -> Recurring {
        Recurring {
            id,
            kind: TxKind::Expense,
            amount: 50_000,
            note: format!("rec{id}"),
            category: None,
            wallet: None,
            frequency: Frequency::Monthly,
            day: 1,
            month: None,
            next_on: d(next_on),
            auto_record: auto,
            remind_before: 1,
            active,
            created_by: 1,
            created_at: Utc.timestamp_opt(0, 0).unwrap(),
            last_recorded_on: None,
            installments: None,
            installments_before: 0,
            installments_paid: 0,
        }
    }

    fn debt(id: i64, due: Option<&str>, settled: bool) -> Debt {
        Debt {
            id,
            direction: DebtDirection::Lent,
            person: "Andi".into(),
            amount: 100_000,
            paid_amount: 40_000,
            remaining: 60_000,
            settled,
            note: String::new(),
            due_on: due.map(d),
            created_at: Utc.timestamp_opt(0, 0).unwrap(),
            wallet: None,
            payments: vec![],
        }
    }

    fn goal(id: i64, deadline: Option<&str>, saved: i64) -> Goal {
        Goal {
            id,
            name: "Motor".into(),
            icon: "🏍️".into(),
            target_amount: 1_000,
            saved_amount: saved,
            deadline: deadline.map(d),
            wallet: None,
            wallet_mode: None,
            created_at: Utc.timestamp_opt(0, 0).unwrap(),
        }
    }

    #[test]
    fn budgets_warn_at_80_and_alarm_when_over() {
        let today = d("2026-12-20");
        let from = d("2026-12-01");
        let items = build(
            today,
            from,
            &[budget(1, 100, 79), budget(2, 100, 85), budget(3, 100, 120)],
            &[],
            &[],
            &[],
        );
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].kind, Kind::BudgetOver);
        assert!(items[0].urgent);
        assert_eq!(items[0].key, "budget:3:2026-12-01:100");
        assert_eq!(items[1].kind, Kind::BudgetWarn);
        assert_eq!(items[1].key, "budget:2:2026-12-01:80");
        assert_eq!(items[1].limit, Some(100));
    }

    #[test]
    fn due_dates_within_three_days_and_overdue_ones() {
        let today = d("2026-12-20");
        let items = build(
            today,
            d("2026-12-01"),
            &[],
            &[
                rec(1, "2026-12-23", false, true),  // in 3 days
                rec(2, "2026-12-24", false, true),  // too far
                rec(3, "2026-12-18", false, true),  // manual, 2 days late
                rec(4, "2026-12-18", true, true),   // auto: the scheduler catches up
                rec(5, "2026-12-20", false, false), // paused
            ],
            &[
                debt(1, Some("2026-12-19"), false),
                debt(2, Some("2026-12-19"), true),
                debt(3, None, false),
            ],
            &[
                goal(1, Some("2026-12-10"), 500),
                goal(2, Some("2026-12-10"), 1_000),
                goal(3, Some("2026-12-30"), 0),
            ],
        );
        let keys: Vec<_> = items.iter().map(|n| n.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "recurring:3:2026-12-18",
                "debt:1:2026-12-19",
                "goal:1:2026-12-10",
                "recurring:1:2026-12-23",
            ]
        );
        assert_eq!(items[0].days, Some(-2));
        assert!(items[0].urgent && items[1].urgent && !items[2].urgent);
        assert_eq!(items[1].amount, 60_000);
        assert_eq!(items[2].amount, 500);
        assert_eq!(items[3].days, Some(3));
    }
}
