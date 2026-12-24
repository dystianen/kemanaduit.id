use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use chrono_tz::Tz;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Day,
    Week,
    Month,
    Year,
}

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    // Callers pass day 1..=28 or a valid month/day, so this cannot fail.
    NaiveDate::from_ymd_opt(y, m, d).unwrap_or(NaiveDate::MIN)
}

fn next_month(y: i32, m: u32) -> (i32, u32) {
    if m == 12 {
        (y + 1, 1)
    } else {
        (y, m + 1)
    }
}

/// Inclusive date range for the period containing `today`.
/// Weeks start on Monday. Months start on `start_day` (clamped to 1..=28).
pub fn range(p: Period, today: NaiveDate, start_day: u32) -> (NaiveDate, NaiveDate) {
    match p {
        Period::Day => (today, today),
        Period::Week => {
            let start = today - Duration::days(today.weekday().num_days_from_monday() as i64);
            (start, start + Duration::days(6))
        }
        Period::Month => {
            let sd = start_day.clamp(1, 28);
            let (y, m) = (today.year(), today.month());
            let (sy, sm) = if today.day() >= sd {
                (y, m)
            } else if m == 1 {
                (y - 1, 12)
            } else {
                (y, m - 1)
            };
            let start = ymd(sy, sm, sd);
            let (ey, em) = next_month(sy, sm);
            let end = ymd(ey, em, sd) - Duration::days(1);
            (start, end)
        }
        Period::Year => (ymd(today.year(), 1, 1), ymd(today.year(), 12, 31)),
    }
}

/// Current date in the given IANA timezone; invalid tz falls back to Asia/Jakarta.
pub fn today_in(tz: &str, now: DateTime<Utc>) -> NaiveDate {
    let tz: Tz = tz.parse().unwrap_or(chrono_tz::Asia::Jakarta);
    now.with_timezone(&tz).date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn utc(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    #[test]
    fn month_default() {
        assert_eq!(
            range(Period::Month, d(2026, 12, 24), 1),
            (d(2026, 12, 1), d(2026, 12, 31))
        );
    }

    #[test]
    fn month_payday_before() {
        assert_eq!(
            range(Period::Month, d(2026, 12, 24), 25),
            (d(2026, 11, 25), d(2026, 12, 24))
        );
    }

    #[test]
    fn month_payday_after() {
        assert_eq!(
            range(Period::Month, d(2026, 12, 25), 25),
            (d(2026, 12, 25), d(2027, 1, 24))
        );
    }

    #[test]
    fn month_payday_january_wraps_back() {
        assert_eq!(
            range(Period::Month, d(2027, 1, 10), 25),
            (d(2026, 12, 25), d(2027, 1, 24))
        );
    }

    #[test]
    fn month_start_day_clamped() {
        assert_eq!(
            range(Period::Month, d(2026, 12, 24), 0),
            range(Period::Month, d(2026, 12, 24), 1)
        );
        assert_eq!(
            range(Period::Month, d(2026, 12, 29), 99),
            range(Period::Month, d(2026, 12, 29), 28)
        );
    }

    #[test]
    fn week_monday() {
        assert_eq!(
            range(Period::Week, d(2026, 12, 24), 1),
            (d(2026, 12, 21), d(2026, 12, 27))
        );
    }

    #[test]
    fn day() {
        let x = d(2026, 12, 24);
        assert_eq!(range(Period::Day, x, 1), (x, x));
    }

    #[test]
    fn year() {
        assert_eq!(
            range(Period::Year, d(2026, 12, 24), 1),
            (d(2026, 1, 1), d(2026, 12, 31))
        );
    }

    #[test]
    fn tz_late_evening() {
        assert_eq!(
            today_in("Asia/Jakarta", utc("2026-12-24T16:30:00Z")),
            d(2026, 12, 24)
        );
    }

    #[test]
    fn tz_after_midnight() {
        assert_eq!(
            today_in("Asia/Jakarta", utc("2026-12-24T17:30:00Z")),
            d(2026, 12, 25)
        );
    }

    #[test]
    fn tz_invalid_falls_back_to_jakarta() {
        assert_eq!(
            today_in("Nope/Nowhere", utc("2026-12-24T17:30:00Z")),
            d(2026, 12, 25)
        );
    }
}
