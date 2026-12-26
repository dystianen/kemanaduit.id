//! Notes on the wallet transactions a debt or a debt payment creates.

use super::Lang;
use crate::domain::types::DebtDirection;

fn cap(s: String) -> String {
    s.chars().take(200).collect()
}

/// The money handed over when the debt was made.
pub fn opening_note(lang: Lang, dir: DebtDirection, person: &str) -> String {
    cap(match (lang, dir) {
        (Lang::Id, DebtDirection::Lent) => format!("Pinjamkan ke {person}"),
        (Lang::Id, DebtDirection::Borrowed) => format!("Pinjaman dari {person}"),
        (Lang::En, DebtDirection::Lent) => format!("Lent to {person}"),
        (Lang::En, DebtDirection::Borrowed) => format!("Borrowed from {person}"),
    })
}

/// A payment (cicilan) on the debt.
pub fn payment_note(lang: Lang, dir: DebtDirection, person: &str) -> String {
    cap(match (lang, dir) {
        (Lang::Id, DebtDirection::Lent) => format!("Cicilan piutang dari {person}"),
        (Lang::Id, DebtDirection::Borrowed) => format!("Cicilan hutang ke {person}"),
        (Lang::En, DebtDirection::Lent) => format!("Repayment from {person}"),
        (Lang::En, DebtDirection::Borrowed) => format!("Repayment to {person}"),
    })
}
