//! Spending insights for a period, compared with the period before:
//! total change, savings rate, categories that grew or shrank, the biggest
//! category, habits (notes that keep coming back), weekends vs weekdays and
//! the largest single expense. Texts are rendered by the caller (web / bot).

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use serde::Serialize;
use sqlx::PgPool;

use super::{
    period::{self, Period},
    reports,
    types::TxKind,
};
use crate::error::AppResult;

/// A category change is worth mentioning from this many rupiah …
const MIN_CHANGE: i64 = 50_000;
/// … and this many percent.
const MIN_PCT: i64 = 20;
/// A note counts as a habit from this many expenses.
const MIN_HABIT: i64 = 3;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Insight {
    /// Total expense vs the previous period.
    TotalChange { before: i64, now: i64, pct: i64 },
    /// Share of income left after expenses.
    Savings { income: i64, expense: i64, pct: i64 },
    /// Expenses higher than income.
    Overspent { income: i64, expense: i64, gap: i64 },
    /// `pct` is `None` when the category had nothing before.
    CategoryUp {
        name: String,
        icon: String,
        before: i64,
        now: i64,
        pct: Option<i64>,
    },
    CategoryDown {
        name: String,
        icon: String,
        before: i64,
        now: i64,
        pct: i64,
    },
    TopCategory {
        name: String,
        icon: String,
        total: i64,
        share: i64,
    },
    Habit {
        note: String,
        count: i64,
        total: i64,
    },
    /// Average spending per weekend day vs per weekday; `ratio_x10` = 25 means 2.5×.
    Weekend {
        weekend_avg: i64,
        weekday_avg: i64,
        ratio_x10: i64,
    },
    Biggest {
        note: String,
        amount: i64,
        date: NaiveDate,
        category: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Insights {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub prev_from: NaiveDate,
    pub prev_to: NaiveDate,
    pub income: i64,
    pub expense: i64,
    pub items: Vec<Insight>,
}

/// The period to compare `from..=to` with: the previous monthly period when
/// `from` starts one (cut to the same number of days for a period in
/// progress), otherwise the same number of days right before.
pub fn previous_range(from: NaiveDate, to: NaiveDate, start_day: u32) -> (NaiveDate, NaiveDate) {
    let len = (to - from).num_days().max(0);
    if period::range(Period::Month, from, start_day).0 == from {
        let (pf, pt) = period::range(Period::Month, from - Duration::days(1), start_day);
        return (pf, pt.min(pf + Duration::days(len)));
    }
    (from - Duration::days(len + 1), from - Duration::days(1))
}

fn pct(before: i64, now: i64) -> i64 {
    if before <= 0 {
        return 0;
    }
    ((now as i128 - before as i128) * 100 / before as i128) as i64
}

pub async fn compute(
    pool: &PgPool,
    gid: i64,
    from: NaiveDate,
    to: NaiveDate,
    start_day: u32,
) -> AppResult<Insights> {
    let (prev_from, prev_to) = previous_range(from, to, start_day);
    let now = reports::totals(pool, gid, from, to).await?;
    let before = reports::totals(pool, gid, prev_from, prev_to).await?;
    let mut items = Vec::new();

    if now.expense > 0 && before.expense > 0 {
        items.push(Insight::TotalChange {
            before: before.expense,
            now: now.expense,
            pct: pct(before.expense, now.expense),
        });
    }
    if now.income > 0 {
        if now.expense > now.income {
            items.push(Insight::Overspent {
                income: now.income,
                expense: now.expense,
                gap: now.expense - now.income,
            });
        } else {
            items.push(Insight::Savings {
                income: now.income,
                expense: now.expense,
                pct: (now.income - now.expense) * 100 / now.income,
            });
        }
    }

    let cats_now = reports::by_category(pool, gid, TxKind::Expense, from, to).await?;
    let cats_before = reports::by_category(pool, gid, TxKind::Expense, prev_from, prev_to).await?;
    let before_of = |id: Option<i64>, name: &str| {
        cats_before
            .iter()
            .find(|c| c.category_id == id && (id.is_some() || c.name == name))
            .map_or(0, |c| c.total)
    };
    let mut ups = Vec::new();
    let mut downs = Vec::new();
    for c in cats_now.iter().filter(|c| c.category_id.is_some()) {
        let b = before_of(c.category_id, &c.name);
        let diff = c.total - b;
        if diff >= MIN_CHANGE && (b == 0 || pct(b, c.total) >= MIN_PCT) {
            ups.push((diff, c, b));
        }
    }
    for b in cats_before.iter().filter(|c| c.category_id.is_some()) {
        let n = cats_now
            .iter()
            .find(|c| c.category_id == b.category_id)
            .map_or(0, |c| c.total);
        let diff = b.total - n;
        if diff >= MIN_CHANGE && pct(b.total, n) <= -MIN_PCT {
            downs.push((diff, b, n));
        }
    }
    ups.sort_by_key(|x| std::cmp::Reverse(x.0));
    downs.sort_by_key(|x| std::cmp::Reverse(x.0));
    for (_, c, b) in ups.into_iter().take(2) {
        items.push(Insight::CategoryUp {
            name: c.name.clone(),
            icon: c.icon.clone(),
            before: b,
            now: c.total,
            pct: (b > 0).then(|| pct(b, c.total)),
        });
    }
    if let Some((_, b, n)) = downs.into_iter().next() {
        items.push(Insight::CategoryDown {
            name: b.name.clone(),
            icon: b.icon.clone(),
            before: b.total,
            now: n,
            pct: pct(b.total, n),
        });
    }
    if let Some(top) = cats_now.iter().find(|c| c.category_id.is_some()) {
        if now.expense > 0 {
            items.push(Insight::TopCategory {
                name: top.name.clone(),
                icon: top.icon.clone(),
                total: top.total,
                share: top.total * 100 / now.expense,
            });
        }
    }

    let habit: Option<(String, i64, i64)> = sqlx::query_as(
        "SELECT min(note), count(*), sum(amount)::BIGINT FROM transactions \
         WHERE group_id = $1 AND kind = 'expense' AND occurred_on BETWEEN $2 AND $3 \
           AND btrim(note) <> '' AND recurring_id IS NULL \
         GROUP BY lower(btrim(note)) HAVING count(*) >= $4 \
         ORDER BY count(*) DESC, sum(amount) DESC LIMIT 1",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .bind(MIN_HABIT)
    .fetch_optional(pool)
    .await?;
    if let Some((note, count, total)) = habit {
        items.push(Insight::Habit {
            note: note.trim().to_string(),
            count,
            total,
        });
    }

    if let Some(w) = weekend(pool, gid, from, to).await? {
        items.push(w);
    }

    let biggest: Option<(String, i64, NaiveDate, Option<String>)> = sqlx::query_as(
        "SELECT t.note, t.amount, t.occurred_on, c.name FROM transactions t \
         LEFT JOIN categories c ON c.id = t.category_id \
         WHERE t.group_id = $1 AND t.kind = 'expense' AND t.occurred_on BETWEEN $2 AND $3 \
         ORDER BY t.amount DESC, t.id DESC LIMIT 1",
    )
    .bind(gid)
    .bind(from)
    .bind(to)
    .fetch_optional(pool)
    .await?;
    if let Some((note, amount, date, category)) = biggest {
        items.push(Insight::Biggest {
            note,
            amount,
            date,
            category,
        });
    }

    Ok(Insights {
        from,
        to,
        prev_from,
        prev_to,
        income: now.income,
        expense: now.expense,
        items,
    })
}

fn is_weekend(d: NaiveDate) -> bool {
    matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
}

/// Weekend days cost at least 1.5× a weekday, over at least two weeks.
async fn weekend(
    pool: &PgPool,
    gid: i64,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<Option<Insight>> {
    let days: Vec<NaiveDate> = from.iter_days().take_while(|d| *d <= to).collect();
    let we_days = days.iter().filter(|d| is_weekend(**d)).count() as i64;
    let wd_days = days.len() as i64 - we_days;
    if we_days < 4 || wd_days < 10 {
        return Ok(None);
    }
    let daily = reports::daily(pool, gid, TxKind::Expense, from, to).await?;
    let (mut we, mut wd) = (0i64, 0i64);
    for d in &daily {
        if is_weekend(d.date) {
            we += d.total;
        } else {
            wd += d.total;
        }
    }
    let (we_avg, wd_avg) = (we / we_days, wd / wd_days);
    if wd_avg <= 0 || we_avg < MIN_CHANGE / 2 {
        return Ok(None);
    }
    let ratio_x10 = we_avg * 10 / wd_avg;
    Ok((ratio_x10 >= 15).then_some(Insight::Weekend {
        weekend_avg: we_avg,
        weekday_avg: wd_avg,
        ratio_x10,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn previous_of_a_month_and_a_partial_month() {
        assert_eq!(
            previous_range(d(2026, 12, 1), d(2026, 12, 31), 1),
            (d(2026, 11, 1), d(2026, 11, 30))
        );
        assert_eq!(
            previous_range(d(2026, 12, 1), d(2026, 12, 10), 1),
            (d(2026, 11, 1), d(2026, 11, 10))
        );
        assert_eq!(
            previous_range(d(2026, 12, 25), d(2027, 1, 24), 25),
            (d(2026, 11, 25), d(2026, 12, 24))
        );
        // Not a period start: the same number of days before.
        assert_eq!(
            previous_range(d(2026, 12, 10), d(2026, 12, 16), 1),
            (d(2026, 12, 3), d(2026, 12, 9))
        );
    }
}
