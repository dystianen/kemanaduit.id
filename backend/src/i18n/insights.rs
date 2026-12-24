//! Bot texts for spending insights (`/insight`, the monthly message).

use chrono::{Datelike, NaiveDate};

use super::{bot, Lang};
use crate::{
    domain::insights::{Insight, Insights},
    util::format_rupiah,
};

fn pick(lang: Lang, id: String, en: String) -> String {
    match lang {
        Lang::Id => id,
        Lang::En => en,
    }
}

fn date(lang: Lang, d: NaiveDate) -> String {
    format!(
        "{} {}",
        d.day(),
        bot::month_short(lang, d.month0() as usize)
    )
}

fn rp(v: i64) -> String {
    format_rupiah(v)
}

fn ratio(x10: i64) -> String {
    if x10 % 10 == 0 {
        format!("{}", x10 / 10)
    } else {
        format!("{}.{}", x10 / 10, x10 % 10)
    }
}

/// One line per insight.
pub fn line(lang: Lang, i: &Insight) -> String {
    match i {
        Insight::TotalChange { before, now, pct } if *pct >= 0 => pick(
            lang,
            format!(
                "📈 Pengeluaran naik {pct}% dari periode sebelumnya ({} → {}).",
                rp(*before),
                rp(*now)
            ),
            format!(
                "📈 Spending is up {pct}% on the previous period ({} → {}).",
                rp(*before),
                rp(*now)
            ),
        ),
        Insight::TotalChange { before, now, pct } => pick(
            lang,
            format!(
                "📉 Pengeluaran turun {}% dari periode sebelumnya ({} → {}). Mantap!",
                -pct,
                rp(*before),
                rp(*now)
            ),
            format!(
                "📉 Spending is down {}% on the previous period ({} → {}). Nice!",
                -pct,
                rp(*before),
                rp(*now)
            ),
        ),
        Insight::Savings { pct, .. } => pick(
            lang,
            format!("💰 Kamu menyisakan {pct}% dari pemasukan."),
            format!("💰 You kept {pct}% of your income."),
        ),
        Insight::Overspent { gap, .. } => pick(
            lang,
            format!("⚠️ Pengeluaran melebihi pemasukan sebesar {}.", rp(*gap)),
            format!("⚠️ You spent {} more than you earned.", rp(*gap)),
        ),
        Insight::CategoryUp {
            name,
            icon,
            before,
            now,
            pct: Some(p),
        } => pick(
            lang,
            format!("{icon} {name} naik {p}% ({} → {}).", rp(*before), rp(*now)),
            format!("{icon} {name} is up {p}% ({} → {}).", rp(*before), rp(*now)),
        ),
        Insight::CategoryUp {
            name, icon, now, ..
        } => pick(
            lang,
            format!("{icon} {name}: {} (sebelumnya tidak ada).", rp(*now)),
            format!("{icon} {name}: {} (nothing the period before).", rp(*now)),
        ),
        Insight::CategoryDown {
            name,
            icon,
            before,
            now,
            pct,
        } => pick(
            lang,
            format!(
                "{icon} {name} turun {}% ({} → {}).",
                -pct,
                rp(*before),
                rp(*now)
            ),
            format!(
                "{icon} {name} is down {}% ({} → {}).",
                -pct,
                rp(*before),
                rp(*now)
            ),
        ),
        Insight::TopCategory {
            name,
            icon,
            total,
            share,
        } => pick(
            lang,
            format!(
                "🏆 Pengeluaran terbesar: {icon} {name}, {} ({share}% dari total).",
                rp(*total)
            ),
            format!(
                "🏆 Biggest spend: {icon} {name}, {} ({share}% of the total).",
                rp(*total)
            ),
        ),
        Insight::Habit { note, count, total } => pick(
            lang,
            format!("☕ \"{note}\" tercatat {count} kali, total {}.", rp(*total)),
            format!(
                "☕ \"{note}\" came up {count} times, {} in total.",
                rp(*total)
            ),
        ),
        Insight::Weekend {
            weekend_avg,
            weekday_avg,
            ratio_x10,
        } => pick(
            lang,
            format!(
                "🎉 Akhir pekan {}× lebih boros: {}/hari vs {}/hari biasa.",
                ratio(*ratio_x10),
                rp(*weekend_avg),
                rp(*weekday_avg)
            ),
            format!(
                "🎉 Weekends cost {}× more: {}/day vs {} on weekdays.",
                ratio(*ratio_x10),
                rp(*weekend_avg),
                rp(*weekday_avg)
            ),
        ),
        Insight::Biggest {
            note,
            amount,
            date: d,
            category,
        } => {
            let what = if note.trim().is_empty() {
                category.clone().unwrap_or_else(|| "-".into())
            } else {
                note.clone()
            };
            pick(
                lang,
                format!(
                    "💸 Transaksi terbesar: {what} {} ({}).",
                    rp(*amount),
                    date(lang, *d)
                ),
                format!(
                    "💸 Largest expense: {what} {} ({}).",
                    rp(*amount),
                    date(lang, *d)
                ),
            )
        }
    }
}

/// Full message: title, totals and the insight lines.
pub fn render(lang: Lang, group: &str, x: &Insights, finished: bool) -> String {
    let range = format!("{} – {}", date(lang, x.from), date(lang, x.to));
    let mut out = if finished {
        pick(
            lang,
            format!("📊 Insight periode lalu ({group})\n{range}"),
            format!("📊 Last period's insights ({group})\n{range}"),
        )
    } else {
        pick(
            lang,
            format!(
                "📊 Insight periode ini ({group})\n{range}, dibanding hari yang sama periode lalu"
            ),
            format!("📊 This period so far ({group})\n{range}, vs the same days last period"),
        )
    };
    out.push_str(&pick(
        lang,
        format!(
            "\n\nPemasukan: {}\nPengeluaran: {}",
            rp(x.income),
            rp(x.expense)
        ),
        format!("\n\nIncome: {}\nSpending: {}", rp(x.income), rp(x.expense)),
    ));
    if x.items.is_empty() {
        out.push_str(&pick(
            lang,
            "\n\nBelum cukup data untuk insight. Catat terus, ya!".into(),
            "\n\nNot enough data for insights yet. Keep recording!".into(),
        ));
        return out;
    }
    out.push('\n');
    for i in &x.items {
        out.push('\n');
        out.push_str(&line(lang, i));
    }
    if !finished {
        out.push_str(&pick(
            lang,
            "\n\nPeriode lalu: /insight lalu".into(),
            "\n\nLast period: /insight last".into(),
        ));
    }
    out
}
