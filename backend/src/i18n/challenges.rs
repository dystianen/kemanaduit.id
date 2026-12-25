//! Bot texts for weekly savings challenges (`/tantangan`).

use super::Lang;
use crate::{
    domain::challenges::{CategoryRef, Challenge, Kind, Offer, Status, WeekState},
    util::format_rupiah,
};

fn pick(lang: Lang, id: String, en: String) -> String {
    match lang {
        Lang::Id => id,
        Lang::En => en,
    }
}

/// One-line description, e.g. "🍜 Makanan & Minuman maks Rp360.000 minggu ini".
pub fn describe(lang: Lang, kind: Kind, category: Option<&CategoryRef>, target: i64) -> String {
    let money = format_rupiah(target);
    match kind {
        Kind::CategoryCap => {
            let cat = category
                .map(|c| format!("{} {}", c.icon, c.name))
                .unwrap_or_else(|| pick(lang, "Kategori".into(), "Category".into()));
            pick(
                lang,
                format!("{cat} maks {money} minggu ini"),
                format!("{cat} under {money} this week"),
            )
        }
        Kind::TotalCap => pick(
            lang,
            format!("💸 Total pengeluaran maks {money} minggu ini"),
            format!("💸 Total spending under {money} this week"),
        ),
        Kind::NoSpend => pick(
            lang,
            format!("🚫 {target} hari tanpa pengeluaran"),
            format!("🚫 {target} no-spend days"),
        ),
        Kind::SaveGoal => pick(
            lang,
            format!("🎯 Setor {money} ke target tabungan"),
            format!("🎯 Put {money} into savings goals"),
        ),
        Kind::RecordDays => pick(
            lang,
            format!("📝 Catat keuangan {target} dari 7 hari"),
            format!("📝 Record your money on {target} of 7 days"),
        ),
    }
}

fn offer_line(lang: Lang, i: usize, o: &Offer) -> String {
    let base = if o.kind.is_cap() && o.baseline > 0 {
        pick(
            lang,
            format!("\n   biasanya {} per minggu", format_rupiah(o.baseline)),
            format!("\n   usually {} a week", format_rupiah(o.baseline)),
        )
    } else {
        String::new()
    };
    format!(
        "{}. {} · +{} XP{base}",
        i + 1,
        describe(lang, o.kind, o.category.as_ref(), o.target),
        o.xp
    )
}

fn amount_or_days(kind: Kind, v: i64) -> String {
    match kind {
        Kind::CategoryCap | Kind::TotalCap | Kind::SaveGoal => format_rupiah(v),
        _ => v.to_string(),
    }
}

/// Status of a picked challenge.
pub fn status(lang: Lang, c: &Challenge) -> String {
    let head = describe(lang, c.kind, c.category.as_ref(), c.target);
    let now = amount_or_days(c.kind, c.current);
    let target = amount_or_days(c.kind, c.target);
    let line = match (c.status, c.kind.is_cap(), c.over) {
        (Status::Won, ..) => pick(
            lang,
            format!("✅ Berhasil! +{} XP", c.xp),
            format!("✅ Done! +{} XP", c.xp),
        ),
        (Status::Lost, ..) => pick(
            lang,
            "❌ Belum berhasil. Coba lagi minggu depan.".into(),
            "❌ Not this time. Try again next week.".into(),
        ),
        (Status::Active, true, true) => pick(
            lang,
            format!("⚠️ Sudah {now}, lewat dari batas {target}."),
            format!("⚠️ {now} so far, over the {target} limit."),
        ),
        (Status::Active, true, false) => pick(
            lang,
            format!(
                "Terpakai {now} dari {target} · sisa {}",
                format_rupiah(c.target - c.current)
            ),
            format!(
                "{now} of {target} used · {} left",
                format_rupiah(c.target - c.current)
            ),
        ),
        (Status::Active, false, _) => pick(
            lang,
            format!("Progres {now} dari {target}"),
            format!("Progress {now} of {target}"),
        ),
    };
    format!("{head}\n{line}")
}

/// `/tantangan`.
pub fn week(lang: Lang, s: &WeekState) -> String {
    let mut out = String::new();
    if let Some(last) = &s.last {
        out.push_str(&pick(lang, "Minggu lalu: ".into(), "Last week: ".into()));
        out.push_str(&status(lang, last).replace('\n', " · "));
        out.push_str("\n\n");
    }
    match &s.current {
        Some(c) => {
            out.push_str(&pick(
                lang,
                "🏁 Tantangan minggu ini\n".into(),
                "🏁 This week's challenge\n".into(),
            ));
            out.push_str(&status(lang, c));
        }
        None => {
            out.push_str(&pick(
                lang,
                "🏁 Pilih tantangan minggu ini (Senin–Minggu):\n\n".into(),
                "🏁 Pick this week's challenge (Monday–Sunday):\n\n".into(),
            ));
            let lines: Vec<String> = s
                .offers
                .iter()
                .enumerate()
                .map(|(i, o)| offer_line(lang, i, o))
                .collect();
            out.push_str(&lines.join("\n"));
        }
    }
    out
}

pub fn btn_pick(lang: Lang, i: usize) -> String {
    pick(lang, format!("Pilih {}", i + 1), format!("Pick {}", i + 1))
}

pub fn picked(lang: Lang, c: &Challenge) -> String {
    pick(
        lang,
        format!(
            "🏁 Tantangan dipilih!\n{}\n\nCek progresnya kapan saja dengan /tantangan atau di dashboard.",
            status(lang, c)
        ),
        format!(
            "🏁 Challenge picked!\n{}\n\nCheck your progress anytime with /challenge or on the dashboard.",
            status(lang, c)
        ),
    )
}

/// Weekly-summary footer: last week's result and a nudge to pick a new one.
pub fn weekly_footer(lang: Lang, s: &WeekState) -> String {
    let mut out = String::new();
    if let Some(last) = &s.last {
        out.push_str("\n\n");
        out.push_str(&pick(
            lang,
            "Tantangan minggu lalu: ".into(),
            "Last week's challenge: ".into(),
        ));
        out.push_str(&status(lang, last).replace('\n', " · "));
    }
    if s.current.is_none() && !s.offers.is_empty() {
        out.push_str("\n\n");
        out.push_str(&pick(
            lang,
            "🏁 Tantangan hemat minggu ini sudah siap: /tantangan".into(),
            "🏁 This week's savings challenges are ready: /challenge".into(),
        ));
    }
    out
}
