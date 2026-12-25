use chrono::{Datelike, NaiveDate};

use crate::{
    domain::{transactions::TxView, types::TxKind},
    i18n::{
        bot::{self, Text},
        Lang,
    },
    util::format_rupiah,
};

pub fn welcome_new(lang: Lang, name: &str) -> String {
    bot::welcome_new(lang, name)
}

pub fn welcome_back(lang: Lang, name: &str) -> String {
    bot::welcome_back(lang, name)
}

pub fn dashboard_link_suffix(lang: Lang, url: &str) -> String {
    bot::dashboard_link_suffix(lang, url)
}

fn category_name(lang: Lang, tx: &TxView) -> &str {
    tx.category
        .as_ref()
        .map(|c| c.name.as_str())
        .unwrap_or(Text::NoCategory.get(lang))
}

fn icon(tx: &TxView) -> &str {
    tx.category
        .as_ref()
        .map(|c| c.icon.as_str())
        .unwrap_or("❔")
}

fn title(lang: Lang, tx: &TxView) -> &str {
    if tx.note.is_empty() {
        category_name(lang, tx)
    } else {
        tx.note.as_str()
    }
}

fn code(tx: &TxView) -> String {
    tx.short_id.to_uppercase()
}

/// `{icon} {title} · {Rp} ({kategori})`, used by undo/hapus/edit/delete.
pub fn compact_line(lang: Lang, tx: &TxView) -> String {
    format!(
        "{} {} · {} ({})",
        icon(tx),
        title(lang, tx),
        format_rupiah(tx.amount),
        category_name(lang, tx)
    )
}

/// `"✅ Pengeluaran tercatat"` / `"✅ Pemasukan tercatat"`.
pub fn recorded_header(lang: Lang, kind: TxKind) -> &'static str {
    match kind {
        TxKind::Expense => Text::RecordedExpense.get(lang),
        TxKind::Income => Text::RecordedIncome.get(lang),
    }
}

/// Header line followed by the optional group line (`"\n📁 Dicatat di grup X"`).
fn head(lang: Lang, header: &str, shared_group: Option<&str>) -> String {
    format!("{header}{}", group_line(lang, shared_group))
}

/// `"📅 20 Des"` (year added when it is not this year) for a transaction not
/// dated today, so a backdated entry (receipt, "kemarin") shows its real day.
fn date_line(lang: Lang, tx: &TxView, today: NaiveDate) -> Option<String> {
    let d = tx.occurred_on;
    (d != today).then(|| {
        let mut s = format!(
            "📅 {} {}",
            d.day(),
            bot::month_short(lang, d.month0() as usize)
        );
        if d.year() != today.year() {
            s.push_str(&format!(" {}", d.year()));
        }
        s
    })
}

/// Single-transaction card. `today` is today's total for the transaction's
/// kind; when `None` the "hari ini" line is left out.
pub fn card(
    lang: Lang,
    header: &str,
    shared_group: Option<&str>,
    tx: &TxView,
    today_date: NaiveDate,
    today: Option<i64>,
) -> String {
    let (direction, today_label) = match tx.kind {
        TxKind::Expense => (Text::FromWallet.get(lang), Text::ExpenseToday.get(lang)),
        TxKind::Income => (Text::IntoWallet.get(lang), Text::IncomeToday.get(lang)),
    };
    let today_line = today
        .map(|t| format!("{today_label}: {}\n", format_rupiah(t)))
        .unwrap_or_default();
    let date = date_line(lang, tx, today_date)
        .map(|d| format!("\n{d}"))
        .unwrap_or_default();
    format!(
        "{}\n\n{} {}\n{}\n{} · {direction} {}{date}\n\n{today_line}{}: {}",
        head(lang, header, shared_group),
        icon(tx),
        title(lang, tx),
        format_rupiah(tx.amount),
        category_name(lang, tx),
        tx.wallet.name,
        Text::Code.get(lang),
        code(tx)
    )
}

pub fn recorded(
    lang: Lang,
    txs: &[TxView],
    today_date: NaiveDate,
    today_income: i64,
    today_expense: i64,
    shared_group: Option<&str>,
) -> String {
    if let [one] = txs {
        let today = match one.kind {
            TxKind::Expense => today_expense,
            TxKind::Income => today_income,
        };
        return card(
            lang,
            recorded_header(lang, one.kind),
            shared_group,
            one,
            today_date,
            Some(today),
        );
    }
    let items: Vec<String> = txs
        .iter()
        .map(|t| {
            let date = date_line(lang, t, today_date)
                .map(|d| format!(" · {d}"))
                .unwrap_or_default();
            format!(
                "{} {} · {}\n   {} · {}{date}",
                icon(t),
                title(lang, t),
                format_rupiah(t.amount),
                category_name(lang, t),
                t.wallet.name
            )
        })
        .collect();
    let mut today = String::new();
    if txs.iter().any(|t| t.kind == TxKind::Income) {
        today.push_str(&format!(
            "{}: {}\n",
            Text::IncomeToday.get(lang),
            format_rupiah(today_income)
        ));
    }
    today.push_str(&format!(
        "{}: {}",
        Text::ExpenseToday.get(lang),
        format_rupiah(today_expense)
    ));
    let codes: Vec<String> = txs.iter().map(code).collect();
    format!(
        "{}\n\n{}\n\n{today}\n{}: {}",
        head(lang, &bot::n_recorded(lang, txs.len()), shared_group),
        items.join("\n"),
        Text::Code.get(lang),
        codes.join(", ")
    )
}

/// The category question for a transaction that is not stored yet.
pub fn category_prompt(lang: Lang, shared_group: Option<&str>, note: &str, amount: i64) -> String {
    let title = if note.is_empty() {
        Text::NoNote.get(lang)
    } else {
        note
    };
    format!(
        "{}\n\n🧾 {title} · {}\n\n{}",
        head(lang, Text::CategoryQuestion.get(lang), shared_group),
        format_rupiah(amount),
        Text::PickBelow.get(lang)
    )
}

/// Question appended to the card after choosing a category.
pub fn keyword_question(lang: Lang, card: &str, keyword: &str, category: &str) -> String {
    format!(
        "{card}\n\n{}",
        bot::keyword_question(lang, keyword, category)
    )
}

pub fn keyword_learned(lang: Lang, card: &str, keyword: &str, category: &str) -> String {
    format!(
        "{card}\n\n{}",
        bot::keyword_learned(lang, keyword, category)
    )
}

pub fn not_found(lang: Lang, code: &str) -> String {
    bot::tx_code_not_found(lang, &code.to_uppercase())
}

/// `+Rp…` for positive values; `format_rupiah` already supplies the minus.
pub fn signed_rupiah(v: i64) -> String {
    if v > 0 {
        format!("+{}", format_rupiah(v))
    } else {
        format_rupiah(v)
    }
}

/// `"\n\n⚠️ Belum dicatat karena tidak ada nominal: a, b"`, or empty when nothing was skipped.
pub fn skipped_line(lang: Lang, raws: &[String]) -> String {
    if raws.is_empty() {
        return String::new();
    }
    bot::skipped(lang, &raws.join(", "))
}

/// `"\n📁 Dicatat di grup <name>"` for a shared group, empty for the Personal group.
pub fn group_line(lang: Lang, shared_group: Option<&str>) -> String {
    shared_group
        .map(|name| bot::group_line(lang, name))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Today" in these tests: the fixtures are dated today.
    const D: NaiveDate = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    use crate::domain::{
        transactions::{CategoryBrief, UserBrief, WalletBrief},
        types::Source,
    };
    use chrono::{NaiveDate, Utc};

    fn tx(kind: TxKind, note: &str, amount: i64, cat: Option<(&str, &str)>, code: &str) -> TxView {
        TxView {
            id: 1,
            short_id: code.into(),
            kind,
            amount,
            note: note.into(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            source: Source::Telegram,
            category: cat.map(|(icon, name)| CategoryBrief {
                id: 1,
                name: name.into(),
                icon: icon.into(),
                color: "#fff".into(),
            }),
            wallet: WalletBrief {
                id: 1,
                name: "Tunai".into(),
            },
            created_by: UserBrief {
                id: 1,
                display_name: "A".into(),
            },
            created_at: Utc::now(),
        }
    }

    fn coffee() -> TxView {
        tx(
            TxKind::Expense,
            "Kopi",
            25_000,
            Some(("🍜", "Makanan & Minuman")),
            "kys03",
        )
    }

    #[test]
    fn single_expense() {
        assert_eq!(
            recorded(Lang::Id, &[coffee()], D, 5_000, 40_000, None),
            "✅ Pengeluaran tercatat\n\n🍜 Kopi\nRp25.000\nMakanan & Minuman · dari Tunai\n\nPengeluaran hari ini: Rp40.000\nKode: KYS03"
        );
    }

    #[test]
    fn single_income_in_shared_group() {
        let t = tx(TxKind::Income, "", 5_000_000, Some(("💰", "Gaji")), "ab123");
        assert_eq!(
            recorded(Lang::Id, &[t], D, 5_000_000, 0, Some("Keluarga")),
            "✅ Pemasukan tercatat\n📁 Dicatat di grup Keluarga\n\n💰 Gaji\nRp5.000.000\nGaji · masuk ke Tunai\n\nPemasukan hari ini: Rp5.000.000\nKode: AB123"
        );
    }

    #[test]
    fn multiple_items_with_codes() {
        let income = tx(TxKind::Income, "Gaji", 1_000, Some(("💰", "Gaji")), "bbb22");
        assert_eq!(
            recorded(Lang::Id, &[coffee(), income], D, 1_000, 25_000, None),
            "✅ 2 transaksi tercatat\n\n🍜 Kopi · Rp25.000\n   Makanan & Minuman · Tunai\n💰 Gaji · Rp1.000\n   Gaji · Tunai\n\nPemasukan hari ini: Rp1.000\nPengeluaran hari ini: Rp25.000\nKode: KYS03, BBB22"
        );
        let two = recorded(Lang::Id, &[coffee(), coffee()], D, 0, 50_000, None);
        assert!(!two.contains("Pemasukan hari ini"));
        assert!(two.ends_with("Kode: KYS03, KYS03"));
    }

    #[test]
    fn compact_line_format() {
        assert_eq!(
            compact_line(Lang::Id, &coffee()),
            "🍜 Kopi · Rp25.000 (Makanan & Minuman)"
        );
    }

    #[test]
    fn uncategorised_uses_question_mark() {
        let t = tx(TxKind::Expense, "", 1_000, None, "zz999");
        assert_eq!(
            compact_line(Lang::Id, &t),
            "❔ Tanpa kategori · Rp1.000 (Tanpa kategori)"
        );
        assert!(card(Lang::Id, "H", None, &t, D, None)
            .starts_with("H\n\n❔ Tanpa kategori\nRp1.000\nTanpa kategori · dari Tunai"));
    }

    #[test]
    fn card_without_today_and_prompt() {
        assert_eq!(
            card(Lang::Id, "✅ Kategori diperbarui", None, &coffee(), D, None),
            "✅ Kategori diperbarui\n\n🍜 Kopi\nRp25.000\nMakanan & Minuman · dari Tunai\n\nKode: KYS03"
        );
        assert_eq!(
            category_prompt(Lang::Id, None, "", 18_000),
            "Transaksi ini masuk kategori apa?\n\n🧾 (tanpa catatan) · Rp18.000\n\nPilih salah satu di bawah 👇"
        );
    }

    #[test]
    fn signed_and_skipped() {
        assert_eq!(signed_rupiah(5_000), "+Rp5.000");
        assert_eq!(signed_rupiah(-5_000), "-Rp5.000");
        assert_eq!(signed_rupiah(0), "Rp0");
        assert_eq!(
            skipped_line(Lang::Id, &["a".into(), "b".into()]),
            "\n\n⚠️ Belum dicatat karena tidak ada nominal: a, b"
        );
    }

    #[test]
    fn backdated_entries_show_their_day() {
        let today = NaiveDate::from_ymd_opt(2026, 1, 6).unwrap();
        let one = recorded(Lang::Id, &[coffee()], today, 0, 0, None);
        assert!(one.contains("\n📅 1 Jan\n"), "{one}");
        let last_year = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();
        let card = card(Lang::En, "H", None, &coffee(), last_year, None);
        assert!(card.contains("📅 1 Jan 2026"), "{card}");
        let two = recorded(Lang::Id, &[coffee(), coffee()], today, 0, 0, None);
        assert!(two.contains(" · 📅 1 Jan"), "{two}");
        assert!(!recorded(Lang::Id, &[coffee()], D, 0, 0, None).contains('📅'));
    }
}

#[cfg(test)]
mod en_tests {
    use super::*;
    use crate::domain::{
        transactions::{UserBrief, WalletBrief},
        types::Source,
    };
    use chrono::{NaiveDate, Utc};

    #[test]
    fn english_card_and_prompt() {
        let t = TxView {
            id: 1,
            short_id: "ab123".into(),
            kind: TxKind::Expense,
            amount: 25_000,
            note: "Coffee".into(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            source: Source::Telegram,
            category: None,
            wallet: WalletBrief {
                id: 1,
                name: "Cash".into(),
            },
            created_by: UserBrief {
                id: 1,
                display_name: "A".into(),
            },
            created_at: Utc::now(),
        };
        assert_eq!(
            recorded(Lang::En, std::slice::from_ref(&t), t.occurred_on, 0, 25_000, Some("Family")),
            "✅ Expense recorded\n📁 Recorded in group Family\n\n❔ Coffee\nRp25.000\nUncategorized · from Cash\n\nSpent today: Rp25.000\nCode: AB123"
        );
        assert_eq!(
            compact_line(Lang::En, &t),
            "❔ Coffee · Rp25.000 (Uncategorized)"
        );
        assert_eq!(
            category_prompt(Lang::En, None, "", 18_000),
            "Which category does this go in?\n\n🧾 (no note) · Rp18.000\n\nPick one below 👇"
        );
    }
}
