//! Bot texts for XP, levels and streaks.

use super::Lang;
use crate::domain::progress::{Progress, Reward};

/// Level title; the web app has the same list in its locales.
pub fn title(lang: Lang, level: i32) -> &'static str {
    let i = match level {
        ..=1 => 0,
        2..=3 => 1,
        4..=5 => 2,
        6..=8 => 3,
        9..=11 => 4,
        12..=15 => 5,
        16..=20 => 6,
        _ => 7,
    };
    match lang {
        Lang::Id => [
            "Pemula", "Pencatat", "Rajin", "Teliti", "Hemat", "Cermat", "Juragan", "Sultan",
        ][i],
        Lang::En => [
            "Beginner",
            "Note-taker",
            "Diligent",
            "Meticulous",
            "Thrifty",
            "Savvy",
            "Boss",
            "Tycoon",
        ][i],
    }
}

fn days(lang: Lang, n: i32) -> String {
    match lang {
        Lang::Id => format!("{n} hari"),
        Lang::En if n == 1 => "1 day".into(),
        Lang::En => format!("{n} days"),
    }
}

/// Line appended to a "recorded" reply, e.g. "✨ +10 XP · 🔥 5 hari".
pub fn reward_line(lang: Lang, r: &Reward) -> String {
    let mut parts = Vec::new();
    if r.gained > 0 {
        parts.push(format!("✨ +{} XP", r.gained));
    }
    if r.streak > 0 {
        parts.push(format!("🔥 {}", days(lang, r.streak)));
    }
    let mut out = if parts.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", parts.join(" · "))
    };
    if let Some(m) = r.milestone {
        out.push('\n');
        out.push_str(&match lang {
            Lang::Id => format!("🏆 Runtutan {m} hari! Pertahankan."),
            Lang::En => format!("🏆 {m}-day streak! Keep it going."),
        });
    }
    if r.level_up {
        out.push('\n');
        out.push_str(&match lang {
            Lang::Id => format!("🎉 Naik ke level {} · {}!", r.level, title(lang, r.level)),
            Lang::En => format!("🎉 Level up: {} · {}!", r.level, title(lang, r.level)),
        });
    }
    out
}

/// Extra line for the evening reminder when a streak is at stake.
pub fn reminder_streak(lang: Lang, streak: i32) -> String {
    match lang {
        Lang::Id => format!(
            "🔥 Runtutanmu {} — catat hari ini biar tidak putus.\n\n",
            days(lang, streak)
        ),
        Lang::En => format!(
            "🔥 Your streak is {} — record something today to keep it.\n\n",
            days(lang, streak)
        ),
    }
}

/// `/xp`: level, XP to the next level, streak and the streak's dots (from where it began).
pub fn summary(lang: Lang, p: &Progress) -> String {
    let week: String = p
        .week
        .iter()
        .map(|d| match d.state {
            crate::domain::progress::DayState::Done => '🟩',
            crate::domain::progress::DayState::Off => '🟨',
            crate::domain::progress::DayState::Missed => '⬛',
            crate::domain::progress::DayState::Pending => '⬜',
            crate::domain::progress::DayState::Upcoming => '◽',
        })
        .collect();
    let left = p.next_level_xp - p.xp;
    match lang {
        Lang::Id => format!(
            "⭐ Level {} · {}\n{} XP · {} XP lagi ke level {}\n\n🔥 Runtutan: {} (terbaik {})\n{week}\n\n\
Dapat XP dari mencatat (+10, maks 5/hari), runtutan harian, setor tabungan (+15), \
tagihan tepat waktu (+10), dan budget yang tidak jebol sebulan (+50). \
Bolos 1 hari per minggu dimaafkan 🟨.",
            p.level,
            title(lang, p.level),
            p.xp,
            left,
            p.level + 1,
            days(lang, p.streak),
            days(lang, p.best_streak),
        ),
        Lang::En => format!(
            "⭐ Level {} · {}\n{} XP · {} XP to level {}\n\n🔥 Streak: {} (best {})\n{week}\n\n\
Earn XP by recording (+10, up to 5/day), daily streaks, savings deposits (+15), \
bills on time (+10) and a month within budget (+50). \
One missed day per week is forgiven 🟨.",
            p.level,
            title(lang, p.level),
            p.xp,
            left,
            p.level + 1,
            days(lang, p.streak),
            days(lang, p.best_streak),
        ),
    }
}
