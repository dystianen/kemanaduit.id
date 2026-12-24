//! Texts for split bills (patungan).

use super::Lang;
use crate::{domain::debts::Debt, util::format_rupiah};

/// Note on each receivable a split creates.
pub fn debt_note(lang: Lang, note: &str) -> String {
    let n = note.trim();
    let out = match (lang, n.is_empty()) {
        (Lang::Id, false) => format!("Patungan: {n}"),
        (Lang::Id, true) => "Patungan".to_string(),
        (Lang::En, false) => format!("Split: {n}"),
        (Lang::En, true) => "Split bill".to_string(),
    };
    out.chars().take(200).collect()
}

/// "2 teman" when people are only counted, not named.
pub fn others(lang: Lang, n: usize) -> String {
    match lang {
        Lang::Id => format!("{n} teman"),
        Lang::En if n == 1 => "1 friend".to_string(),
        Lang::En => format!("{n} friends"),
    }
}

pub fn usage(lang: Lang) -> String {
    match lang {
        Lang::Id => "Patungan: bagianmu dicatat sebagai pengeluaran, bagian orang lain jadi piutang.\n\
/patungan makan 300rb andi budi\n\
/patungan kado 450rb sama andi, citra\n\
Atau langsung: makan 300rb dibagi 3"
            .into(),
        Lang::En => "Split bill: your share is recorded as an expense, the others' shares become money owed to you.\n\
/split dinner 300k andi budi\n\
/split gift 450k with andi, citra\n\
Or just: dinner 300k split 3"
            .into(),
    }
}

pub fn done(lang: Lang, note: &str, total: i64, mine: i64, debts: &[Debt]) -> String {
    let who = debts
        .iter()
        .map(|d| format!("{} {}", d.person, format_rupiah(d.amount)))
        .collect::<Vec<_>>()
        .join(", ");
    match lang {
        Lang::Id => format!(
            "🍽 Patungan: {note} — {}\nBagianmu: {} (dicatat sebagai pengeluaran)\nPiutang: {who}\nKalau sudah dibayar: /bayar NAMA",
            format_rupiah(total),
            format_rupiah(mine)
        ),
        Lang::En => format!(
            "🍽 Split: {note} — {}\nYour share: {} (recorded as an expense)\nOwed to you: {who}\nWhen they pay: /paid NAME",
            format_rupiah(total),
            format_rupiah(mine)
        ),
    }
}
