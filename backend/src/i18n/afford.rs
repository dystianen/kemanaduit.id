//! Bot answers for "Boleh beli nggak?" (`/bolehbeli`, `/canibuy`).

use chrono::{Datelike, NaiveDate};

use super::{bot, Lang};
use crate::{
    domain::afford::{Assessment, Reason, Verdict},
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

pub fn usage(lang: Lang) -> String {
    pick(
        lang,
        "Format: /bolehbeli BARANG HARGA\n\
Contoh: /bolehbeli sepatu 800rb\n\
Atau tanya langsung: boleh beli sepatu 800rb?"
            .into(),
        "Format: /canibuy ITEM PRICE\n\
Example: /canibuy shoes 800k\n\
Or just ask: can I buy shoes 800k?"
            .into(),
    )
}

pub fn render(lang: Lang, a: &Assessment) -> String {
    let rp = format_rupiah;
    let item = if a.item.is_empty() {
        pick(lang, "Ini".into(), "This".into())
    } else {
        let mut chars = a.item.chars();
        chars
            .next()
            .map(|c| c.to_uppercase().chain(chars).collect())
            .unwrap_or_default()
    };
    let until = date(lang, a.period_end);
    let headline = match a.verdict {
        Verdict::Yes => pick(
            lang,
            format!("✅ Boleh! {item} {} masih aman.", rp(a.amount)),
            format!("✅ Go for it! {item} for {} fits.", rp(a.amount)),
        ),
        Verdict::Careful => pick(
            lang,
            format!("⚠️ Boleh, tapi hati-hati. {item} {}", rp(a.amount)),
            format!("⚠️ You can, but be careful. {item} for {}", rp(a.amount)),
        ),
        Verdict::No => pick(
            lang,
            format!("❌ Sebaiknya tunda dulu. {item} {}", rp(a.amount)),
            format!("❌ Better wait. {item} for {}", rp(a.amount)),
        ),
    };
    let cat = a
        .category
        .as_ref()
        .map(|c| format!("{} {}", c.icon, c.name))
        .unwrap_or_default();
    let why = match a.reason {
        Reason::Fits => pick(
            lang,
            format!(
                "Setelah beli, masih ada uang longgar {} sampai {until}.",
                rp(a.free_after)
            ),
            format!(
                "After buying it you still have {} to spare until {until}.",
                rp(a.free_after)
            ),
        ),
        Reason::BigShare => pick(
            lang,
            format!(
                "Ini lebih dari separuh uang longgarmu ({}) sampai {until}.",
                rp(a.free_before)
            ),
            format!(
                "That's more than half of your spare money ({}) until {until}.",
                rp(a.free_before)
            ),
        ),
        Reason::OverBudget => {
            let b = a.budget.as_ref();
            let left = b
                .map(|b| b.budget.saturating_sub(b.spent).max(0))
                .unwrap_or(0);
            let over = b.map(|b| -b.left_after).unwrap_or(0);
            pick(
                lang,
                format!(
                    "Budget {cat} tinggal {}; kalau beli, lewat {}.",
                    rp(left),
                    rp(over)
                ),
                format!(
                    "Only {} is left in the {cat} budget; this goes {} over.",
                    rp(left),
                    rp(over)
                ),
            )
        }
        Reason::Short => pick(
            lang,
            format!(
                "Kalau beli, uangmu kurang sekitar {} sampai gajian ({until}).",
                rp(-a.free_after)
            ),
            format!(
                "After buying it you'd be about {} short until payday ({until}).",
                rp(-a.free_after)
            ),
        ),
        Reason::NoBalance => pick(
            lang,
            format!("Saldo semua kantong ({}) belum cukup.", rp(a.balance)),
            format!(
                "All your wallets together ({}) aren't enough.",
                rp(a.balance)
            ),
        ),
    };

    let mut lines = vec![headline, why, String::new()];
    lines.push(pick(
        lang,
        format!("💰 Saldo semua kantong: {}", rp(a.balance)),
        format!("💰 All wallets: {}", rp(a.balance)),
    ));
    if a.savings_locked > 0 {
        lines.push(pick(
            lang,
            format!("🐷 Uang tabungan (tidak dipakai): {}", rp(a.savings_locked)),
            format!("🐷 Savings (kept aside): {}", rp(a.savings_locked)),
        ));
    }
    lines.push(pick(
        lang,
        format!(
            "🛒 Perkiraan pengeluaran {} hari lagi: {} (± {}/hari)",
            a.days_left,
            rp(a.expected_spend),
            rp(a.daily_spend)
        ),
        format!(
            "🛒 Expected spending, next {} days: {} (± {}/day)",
            a.days_left,
            rp(a.expected_spend),
            rp(a.daily_spend)
        ),
    ));
    if a.goals_reserve > 0 {
        lines.push(pick(
            lang,
            format!("🎯 Jatah target tabungan: {}", rp(a.goals_reserve)),
            format!("🎯 Savings goals share: {}", rp(a.goals_reserve)),
        ));
    }
    if a.debts_due > 0 {
        lines.push(pick(
            lang,
            format!("💸 Hutang jatuh tempo: {}", rp(a.debts_due)),
            format!("💸 Debts due: {}", rp(a.debts_due)),
        ));
    }
    if a.bills_due > 0 {
        lines.push(pick(
            lang,
            format!("🔁 Tagihan rutin sampai akhir periode: {}", rp(a.bills_due)),
            format!("🔁 Recurring bills until period end: {}", rp(a.bills_due)),
        ));
    }
    lines.push(pick(
        lang,
        format!("= Uang longgar: {}", rp(a.free_before)),
        format!("= Spare money: {}", rp(a.free_before)),
    ));
    if let (Some(b), false) = (&a.budget, a.reason == Reason::OverBudget) {
        lines.push(pick(
            lang,
            format!("Budget {cat}: sisa {} setelah beli", rp(b.left_after)),
            format!("{cat} budget: {} left after buying", rp(b.left_after)),
        ));
    }
    if a.no_history {
        lines.push(String::new());
        lines.push(pick(
            lang,
            "Belum ada catatan pengeluaran 30 hari terakhir, jadi perkiraannya belum akurat."
                .into(),
            "No expenses recorded in the last 30 days, so the estimate is rough.".into(),
        ));
    }
    if a.verdict == Verdict::No && !a.item.is_empty() {
        lines.push(String::new());
        lines.push(pick(
            lang,
            format!("Mau nabung dulu? /target {} {}", a.item, a.amount),
            format!("Save up first? /goal {} {}", a.item, a.amount),
        ));
    }
    lines.join("\n")
}
