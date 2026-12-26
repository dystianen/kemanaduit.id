//! Texts of Web Push notifications: short, since phones cut them off after a line or two.

use super::Lang;

/// Daily reminder when nothing was recorded today; mentions the streak when there is one.
pub fn reminder(lang: Lang, streak: i32) -> (String, String) {
    match (lang, streak > 0) {
        (Lang::Id, true) => (
            format!("🔥 Runtutan {streak} hari, jangan putus"),
            "Hari ini belum ada catatan. Ada pengeluaran yang terlewat?".into(),
        ),
        (Lang::Id, false) => (
            "📝 Hari ini belum ada catatan".into(),
            "Ada pengeluaran yang terlewat? Catat sekarang, cuma sebentar.".into(),
        ),
        (Lang::En, true) => (
            format!("🔥 {streak}-day streak, keep it going"),
            "Nothing recorded today yet. Missed any spending?".into(),
        ),
        (Lang::En, false) => (
            "📝 Nothing recorded today".into(),
            "Missed any spending? Record it now, it only takes a moment.".into(),
        ),
    }
}

/// Budget crossed 80% (or used up at 100%).
pub fn budget(
    lang: Lang,
    icon: &str,
    name: &str,
    threshold: i16,
    spent: &str,
    budget: &str,
) -> (String, String) {
    let used_up = threshold >= 100;
    match lang {
        Lang::Id => (
            if used_up {
                format!("🔴 Budget {icon} {name} habis")
            } else {
                format!("🟠 Budget {icon} {name} terpakai {threshold}%")
            },
            format!("{spent} dari {budget} periode ini."),
        ),
        Lang::En => (
            if used_up {
                format!("🔴 {icon} {name} budget used up")
            } else {
                format!("🟠 {threshold}% of {icon} {name} budget used")
            },
            format!("{spent} of {budget} this period."),
        ),
    }
}

/// Sent from Settings to check that notifications arrive on this device.
pub fn test(lang: Lang) -> (String, String) {
    match lang {
        Lang::Id => (
            "Notifikasi aktif ✅".into(),
            "Pengingat harian dan peringatan budget akan muncul seperti ini.".into(),
        ),
        Lang::En => (
            "Notifications are on ✅".into(),
            "Daily reminders and budget alerts will show up like this.".into(),
        ),
    }
}
