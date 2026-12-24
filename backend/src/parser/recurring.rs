//! Schedule phrases for `/rutin`: "tgl 15", "tiap senin", "akhir bulan",
//! "day 15", "every monday", "month end".

/// A parsed schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    /// Day of month 1..=31 (31 = month end).
    Monthly(i16),
    /// ISO weekday 1..=7 (Monday = 1).
    Weekly(u32),
}

const WEEKDAYS: &[(&str, u32)] = &[
    ("senin", 1),
    ("selasa", 2),
    ("rabu", 3),
    ("kamis", 4),
    ("jumat", 5),
    ("jum'at", 5),
    ("sabtu", 6),
    ("minggu", 7),
    ("ahad", 7),
    ("monday", 1),
    ("tuesday", 2),
    ("wednesday", 3),
    ("thursday", 4),
    ("friday", 5),
    ("saturday", 6),
    ("sunday", 7),
];

/// Words that only introduce a schedule and are dropped with it.
const FILLERS: &[&str] = &["tiap", "setiap", "every", "each", "on", "at", "per", "pada"];
const DAY_WORDS: &[&str] = &["tgl", "tgl.", "tanggal", "day", "date"];

/// Splits `text` into the schedule (if any) and the rest (item and amount).
pub fn parse_schedule(text: &str) -> (Option<Schedule>, String) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let mut found: Option<(Schedule, usize, usize)> = None; // (schedule, start, end exclusive)
    for i in 0..lower.len() {
        let w = lower[i].as_str();
        if DAY_WORDS.contains(&w) {
            if let Some(n) = lower.get(i + 1).and_then(|n| n.parse::<i16>().ok()) {
                if (1..=31).contains(&n) {
                    found = Some((Schedule::Monthly(n), i, i + 2));
                    break;
                }
            }
        }
        if let Some(&(_, wd)) = WEEKDAYS.iter().find(|(name, _)| *name == w) {
            found = Some((Schedule::Weekly(wd), i, i + 1));
            break;
        }
        let pair = (w, lower.get(i + 1).map(String::as_str));
        if matches!(pair, ("akhir", Some("bulan")) | ("month", Some("end"))) {
            found = Some((Schedule::Monthly(31), i, i + 2));
            break;
        }
        if matches!(pair, ("end", Some("of")))
            && lower.get(i + 2).map(String::as_str) == Some("month")
        {
            found = Some((Schedule::Monthly(31), i, i + 3));
            break;
        }
    }
    let Some((schedule, mut start, end)) = found else {
        return (None, text.trim().to_string());
    };
    // Drop "tiap"/"setiap"/"every" (and "the") before the phrase.
    while start > 0 && (FILLERS.contains(&lower[start - 1].as_str()) || lower[start - 1] == "the") {
        start -= 1;
    }
    let rest: Vec<&str> = words[..start]
        .iter()
        .chain(words[end..].iter())
        .copied()
        .collect();
    (Some(schedule), rest.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules() {
        assert_eq!(
            parse_schedule("netflix 54rb tgl 15"),
            (Some(Schedule::Monthly(15)), "netflix 54rb".into())
        );
        assert_eq!(
            parse_schedule("gaji 8jt setiap tanggal 25"),
            (Some(Schedule::Monthly(25)), "gaji 8jt".into())
        );
        assert_eq!(
            parse_schedule("futsal 50rb tiap Senin"),
            (Some(Schedule::Weekly(1)), "futsal 50rb".into())
        );
        assert_eq!(
            parse_schedule("kos 1,5jt akhir bulan"),
            (Some(Schedule::Monthly(31)), "kos 1,5jt".into())
        );
        assert_eq!(
            parse_schedule("rent 1.5m at the end of month"),
            (Some(Schedule::Monthly(31)), "rent 1.5m".into())
        );
        assert_eq!(
            parse_schedule("gym 300k every friday"),
            (Some(Schedule::Weekly(5)), "gym 300k".into())
        );
        assert_eq!(
            parse_schedule("netflix 54rb"),
            (None, "netflix 54rb".into())
        );
        assert_eq!(parse_schedule("tgl 40 x"), (None, "tgl 40 x".into()));
    }
}
