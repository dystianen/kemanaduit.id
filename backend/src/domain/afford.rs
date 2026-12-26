//! "Boleh beli nggak?": can the group afford a purchase without running short
//! before the next payday? Plain rules on the group's own numbers, no AI:
//!
//! free money = balance of every wallet
//!            − savings kept in wallets (set aside for goals, or dedicated savings wallets)
//!            − expected spending until the period ends (average of the last 30 days)
//!            − recurring bills still due this period
//!            − debts the group owes that fall due before the period ends
//!
//! The purchase is "no" only when it does not fit the free money (the group would really
//! run short). Savings goals are a plan, not a bill: this period's share of each goal with a
//! deadline (minus what was already put in this period) only makes a purchase "careful"
//! when it eats into that share. "Careful" also when it takes more than half of the free
//! money or breaks the category budget.

use chrono::{Duration, NaiveDate};
use serde::Serialize;
use sqlx::PgPool;

use super::{
    budgets, categories, debts, goals,
    period::{self, Period},
    recurring,
    types::DebtDirection,
    wallets,
};
use crate::{error::AppResult, parser};

/// Days of history behind the daily spending average.
pub const HISTORY_DAYS: i64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Yes,
    Careful,
    No,
}

/// The main reason behind the verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// Fits comfortably.
    Fits,
    /// Fits, but takes more than half of the free money.
    BigShare,
    /// Fits, but leaves too little to put this period's share into the savings goals.
    Goals,
    /// Fits the free money but goes over the category budget.
    OverBudget,
    /// Fits the balance, but leaves too little for the rest of the period.
    Short,
    /// More than the balance of every wallet together.
    NoBalance,
}

#[derive(Debug, Clone, Serialize)]
pub struct CategoryInfo {
    pub id: i64,
    pub name: String,
    pub icon: String,
}

/// One savings goal's part of this period's plan.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GoalShare {
    pub name: String,
    pub icon: String,
    /// Still to put in this period (already-made deposits this period are taken off).
    pub share: i64,
    pub deadline: NaiveDate,
    /// The deadline has passed and the goal isn't reached: nothing is planned for it.
    pub overdue: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BudgetInfo {
    pub budget: i64,
    pub spent: i64,
    /// Budget left after the purchase; negative = over budget.
    pub left_after: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Assessment {
    pub verdict: Verdict,
    pub reason: Reason,
    pub item: String,
    pub amount: i64,
    pub category: Option<CategoryInfo>,
    pub balance: i64,
    /// Part of the balance that is savings: set aside for goals or in a
    /// dedicated savings wallet. Not spendable.
    pub savings_locked: i64,
    pub daily_spend: i64,
    /// Days from today to the end of the period, today included.
    pub days_left: i64,
    pub period_end: NaiveDate,
    pub expected_spend: i64,
    /// Sum of the goals' shares still to put in this period. Not taken off the free money.
    pub goals_reserve: i64,
    pub goals: Vec<GoalShare>,
    pub debts_due: i64,
    /// Recurring expenses still due this period (bills, subscriptions).
    pub bills_due: i64,
    /// Money that can be spent until the period ends, before the purchase.
    pub free_before: i64,
    /// Same after the purchase; negative = short by that much.
    pub free_after: i64,
    /// How much of this period's goal shares the purchase leaves uncovered (0 = none).
    pub goals_short: i64,
    pub budget: Option<BudgetInfo>,
    /// No expense at all in the last 30 days: the estimate has nothing to go on.
    pub no_history: bool,
}

/// Numbers gathered from the database; [`judge`] is pure.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub amount: i64,
    pub balance: i64,
    pub savings_locked: i64,
    pub spent_30d: i64,
    pub days_left: i64,
    pub goals_reserve: i64,
    pub debts_due: i64,
    pub bills_due: i64,
    pub budget: Option<(i64, i64)>, // (budget, spent this period)
}

pub struct Judged {
    pub verdict: Verdict,
    pub reason: Reason,
    pub daily_spend: i64,
    pub expected_spend: i64,
    pub free_before: i64,
    pub free_after: i64,
    pub goals_short: i64,
    pub budget: Option<BudgetInfo>,
}

fn ceil_div(a: i64, b: i64) -> i64 {
    if b <= 0 {
        return a;
    }
    (a + b - 1) / b
}

pub fn judge(i: &Inputs) -> Judged {
    let daily_spend = ceil_div(i.spent_30d.max(0), HISTORY_DAYS);
    let expected_spend = daily_spend.saturating_mul(i.days_left.max(0));
    let free_before = i
        .balance
        .saturating_sub(i.savings_locked)
        .saturating_sub(expected_spend)
        .saturating_sub(i.debts_due)
        .saturating_sub(i.bills_due);
    let free_after = free_before.saturating_sub(i.amount);
    let budget = i.budget.map(|(budget, spent)| BudgetInfo {
        budget,
        spent,
        left_after: budget.saturating_sub(spent).saturating_sub(i.amount),
    });
    let over_budget = budget.as_ref().is_some_and(|b| b.left_after < 0);
    // Goal money the purchase takes away: what the goals still need minus what is left over
    // after buying, but never more than the purchase itself (the rest was short anyway).
    let goals_short = i
        .goals_reserve
        .saturating_sub(free_after.max(0))
        .min(i.amount)
        .max(0);

    let (verdict, reason) = if i.amount > i.balance.saturating_sub(i.savings_locked) {
        (Verdict::No, Reason::NoBalance)
    } else if free_after < 0 {
        (Verdict::No, Reason::Short)
    } else if over_budget {
        (Verdict::Careful, Reason::OverBudget)
    } else if goals_short > 0 {
        (Verdict::Careful, Reason::Goals)
    } else if i.amount.saturating_mul(2) > free_before {
        (Verdict::Careful, Reason::BigShare)
    } else {
        (Verdict::Yes, Reason::Fits)
    };
    Judged {
        verdict,
        reason,
        daily_spend,
        expected_spend,
        free_before,
        free_after,
        goals_short,
        budget,
    }
}

/// Amount to put aside this period for a goal: what was left when the period began, spread
/// over the whole months until the deadline (at least one), rounded up to Rp1.000, minus what
/// was already put in this period. A passed deadline plans nothing (see [`GoalShare::overdue`]).
pub fn goal_share(
    target: i64,
    saved: i64,
    saved_this_period: i64,
    deadline: NaiveDate,
    today: NaiveDate,
) -> i64 {
    if deadline < today {
        return 0;
    }
    let left_at_start = target.saturating_sub(saved.saturating_sub(saved_this_period));
    if left_at_start <= 0 {
        return 0;
    }
    let days = (deadline - today).num_days().max(0);
    let months = ((days as f64) / 30.44).ceil().max(1.0) as i64;
    let per_month = (ceil_div(ceil_div(left_at_start, months), 1_000) * 1_000).min(left_at_start);
    per_month
        .saturating_sub(saved_this_period.max(0))
        .min(target.saturating_sub(saved))
        .max(0)
}

pub async fn assess(
    pool: &PgPool,
    gid: i64,
    item: &str,
    amount: i64,
    today: NaiveDate,
    start_day: u32,
) -> AppResult<Assessment> {
    let (from, period_end) = period::range(Period::Month, today, start_day);
    let days_left = (period_end - today).num_days() + 1;

    let list = wallets::list(pool, gid).await?;
    let balance = list
        .iter()
        .fold(0_i64, |acc, w| acc.saturating_add(w.balance));
    let spendable = list
        .iter()
        .fold(0_i64, |acc, w| acc.saturating_add(w.spendable()));
    let savings_locked = balance.saturating_sub(spendable);

    let since = today - Duration::days(HISTORY_DAYS - 1);
    // Recurring bills are counted separately (bills_due), so they are left
    // out of the daily average.
    let (spent_30d, count): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount), 0)::BIGINT, COUNT(*) FROM transactions \
         WHERE group_id = $1 AND kind = 'expense' AND recurring_id IS NULL \
         AND occurred_on BETWEEN $2 AND $3",
    )
    .bind(gid)
    .bind(since)
    .bind(today)
    .fetch_one(pool)
    .await?;

    // Deposits made since the period began, per goal.
    let this_period: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT e.goal_id, COALESCE(SUM(e.amount), 0)::BIGINT FROM goal_entries e \
         JOIN goals g ON g.id = e.goal_id \
         WHERE g.group_id = $1 AND e.created_at >= $2::date GROUP BY e.goal_id",
    )
    .bind(gid)
    .bind(from)
    .fetch_all(pool)
    .await?;
    let mut goal_list: Vec<GoalShare> = goals::list(pool, gid)
        .await?
        .iter()
        .filter(|g| g.saved_amount < g.target_amount)
        .filter_map(|g| {
            let d = g.deadline?;
            let now = this_period
                .iter()
                .find(|(id, _)| *id == g.id)
                .map_or(0, |(_, a)| *a);
            let share = goal_share(g.target_amount, g.saved_amount, now, d, today);
            let overdue = d < today;
            (share > 0 || overdue).then(|| GoalShare {
                name: g.name.clone(),
                icon: g.icon.clone(),
                share,
                deadline: d,
                overdue,
            })
        })
        .collect();
    // Planned goals first, then the overdue notes.
    goal_list.sort_by_key(|g| g.overdue);
    let goals_reserve = goal_list
        .iter()
        .fold(0_i64, |acc, g| acc.saturating_add(g.share));

    let debts_due = debts::list(pool, gid)
        .await?
        .iter()
        .filter(|d| {
            d.direction == DebtDirection::Borrowed
                && !d.settled
                && d.due_on.is_some_and(|due| due <= period_end)
        })
        .fold(0_i64, |acc, d| acc.saturating_add(d.remaining));

    let bills_due = recurring::upcoming_expense(pool, gid, period_end).await?;

    let cats = categories::refs(pool, gid).await?;
    let category = match parser::category_in(item, &cats) {
        Some(id) => {
            let c = categories::get(pool, gid, id).await?;
            Some(CategoryInfo {
                id: c.id,
                name: c.name,
                icon: c.icon,
            })
        }
        None => None,
    };
    let budget = match &category {
        Some(c) => budgets::status(pool, gid, from, period_end)
            .await?
            .into_iter()
            .find(|b| b.category_id == c.id)
            .map(|b| (b.budget, b.spent)),
        None => None,
    };

    let j = judge(&Inputs {
        amount,
        balance,
        savings_locked,
        spent_30d,
        days_left,
        goals_reserve,
        debts_due,
        bills_due,
        budget,
    });
    Ok(Assessment {
        verdict: j.verdict,
        reason: j.reason,
        item: item.trim().to_string(),
        amount,
        category,
        balance,
        savings_locked,
        daily_spend: j.daily_spend,
        days_left,
        period_end,
        expected_spend: j.expected_spend,
        goals_reserve,
        goals: goal_list,
        debts_due,
        bills_due,
        free_before: j.free_before,
        free_after: j.free_after,
        goals_short: j.goals_short,
        budget: j.budget,
        no_history: count == 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Inputs {
        Inputs {
            amount: 500_000,
            balance: 5_000_000,
            savings_locked: 0,
            spent_30d: 3_000_000, // Rp100rb a day
            days_left: 10,
            goals_reserve: 1_000_000,
            debts_due: 0,
            bills_due: 0,
            budget: None,
        }
    }

    #[test]
    fn fits_comfortably() {
        let j = judge(&Inputs {
            goals_reserve: 0,
            ..base()
        });
        assert_eq!(j.daily_spend, 100_000);
        assert_eq!(j.expected_spend, 1_000_000);
        assert_eq!(j.free_before, 4_000_000);
        assert_eq!(j.free_after, 3_500_000);
        assert_eq!(j.goals_short, 0);
        assert_eq!((j.verdict, j.reason), (Verdict::Yes, Reason::Fits));
    }

    #[test]
    fn goals_are_a_plan_not_a_bill() {
        // Free 4jt, goals still need 1jt this period. 500rb leaves 3,5jt: fine.
        let j = judge(&base());
        assert_eq!(j.free_before, 4_000_000, "goals are not taken off");
        assert_eq!((j.verdict, j.reason), (Verdict::Yes, Reason::Fits));
        // A huge goal share never turns a purchase that fits into "no".
        let j = judge(&Inputs {
            amount: 300_000,
            goals_reserve: 57_200_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::Careful, Reason::Goals));
        assert_eq!(j.goals_short, 300_000, "at most the price itself");
        // 3,5jt of 4jt free leaves 500rb, so the 1jt goal share is 500rb short.
        let j = judge(&Inputs {
            amount: 3_500_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::Careful, Reason::Goals));
        assert_eq!(j.goals_short, 500_000);
    }

    #[test]
    fn big_share_is_careful() {
        let j = judge(&Inputs {
            amount: 2_500_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::Careful, Reason::BigShare));
    }

    #[test]
    fn short_and_no_balance() {
        let j = judge(&Inputs {
            amount: 4_500_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::No, Reason::Short));
        assert_eq!(j.free_after, -500_000);
        let j = judge(&Inputs {
            amount: 6_000_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::No, Reason::NoBalance));
    }

    #[test]
    fn budget_breaks_are_careful() {
        let j = judge(&Inputs {
            budget: Some((1_000_000, 800_000)),
            goals_reserve: 0,
            ..base()
        });
        assert_eq!(
            (j.verdict, j.reason),
            (Verdict::Careful, Reason::OverBudget)
        );
        assert_eq!(j.budget.unwrap().left_after, -300_000);
    }

    #[test]
    fn savings_are_not_spendable() {
        let j = judge(&Inputs {
            savings_locked: 2_500_000,
            goals_reserve: 0,
            ..base()
        });
        assert_eq!(j.free_before, 1_500_000);
        assert_eq!(
            judge(&Inputs {
                amount: 1_000_000,
                savings_locked: 2_500_000,
                goals_reserve: 0,
                ..base()
            })
            .reason,
            Reason::BigShare
        );
        let j = judge(&Inputs {
            amount: 3_000_000,
            savings_locked: 2_500_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::No, Reason::NoBalance));
    }

    #[test]
    fn debts_due_count() {
        let j = judge(&Inputs {
            debts_due: 3_800_000,
            ..base()
        });
        assert_eq!((j.verdict, j.reason), (Verdict::No, Reason::Short));
    }

    #[test]
    fn goal_share_spreads_over_months() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        let in_4_months = NaiveDate::from_ymd_opt(2027, 4, 24).unwrap();
        assert_eq!(
            goal_share(5_000_000, 1_000_000, 0, in_4_months, today),
            1_000_000
        );
        // 400rb already put in this period: 600rb still to go.
        assert_eq!(
            goal_share(5_000_000, 1_400_000, 400_000, in_4_months, today),
            600_000
        );
        // Put in more than this month's share: nothing left to plan.
        assert_eq!(
            goal_share(5_000_000, 2_500_000, 1_500_000, in_4_months, today),
            0
        );
        // Past deadline: nothing planned (shown as overdue instead).
        let past = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        assert_eq!(goal_share(5_000_000, 4_500_000, 0, past, today), 0);
        assert_eq!(goal_share(5_000_000, 5_000_000, 0, in_4_months, today), 0);
        // Rounded up to Rp1.000.
        assert_eq!(
            goal_share(2_500_500, 0, 0, today + Duration::days(45), today),
            1_251_000
        );
    }
}
