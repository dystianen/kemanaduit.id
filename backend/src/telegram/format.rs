use crate::{
    domain::{transactions::TxView, types::TxKind},
    util::format_rupiah,
};

pub const HELP_TEXT: &str = "✦ Northstar, asisten pencatat keuanganmu\n\
\n\
Cara mencatat\n\
Kirim nama dan nominalnya, contohnya:\n\
• kopi 18rb\n\
• makan siang 25 ribu pakai gopay\n\
• kopi 18rb, parkir 5rb (sekaligus)\n\
• +5jt gaji (pemasukan)\n\
\n\
Lihat ringkasan\n\
/hari, /minggu, /bulan: ringkasan keuangan\n\
/saldo: saldo tiap kantong\n\
\n\
Ubah catatan\n\
/undo: batalkan transaksi terakhir\n\
/hapus KODE: hapus transaksi\n\
/edit KODE 30rb: ubah nominal\n\
/edit KODE kopi susu: ubah catatan\n\
\n\
Lainnya\n\
/grup: pindah grup (pribadi atau keluarga)\n\
/gajian 25: atur tanggal mulai periode bulanan\n\
/dashboard: buka dashboard";

pub const NO_AMOUNT: &str = "Aku belum menemukan nominalnya 🤔\n\
Tulis nama dan jumlahnya, contohnya:\n\
• kopi 18rb\n\
• makan siang 25 ribu pakai gopay\n\
• +5jt gaji (pemasukan)";

pub const NEED_START: &str = "Halo! Ketik /start dulu supaya akunmu dibuat.";

pub const NEW_USER_WELCOME_TAIL: &str =
    "Selamat datang di Northstar. Di sini kamu cukup chat untuk mencatat keuangan.\n\
\n\
Coba kirim:\n\
• kopi 18rb\n\
• makan siang 25rb pakai gopay\n\
• +5jt gaji\n\
\n\
Ketik /help untuk melihat semua perintah.";

pub fn welcome_new(name: &str) -> String {
    format!("Halo, {name}! 👋\n{NEW_USER_WELCOME_TAIL}")
}

pub fn welcome_back(name: &str) -> String {
    format!("Halo lagi, {name}! 👋\nKirim transaksi kapan saja, misalnya: makan siang 25rb.")
}

pub fn dashboard_link_suffix(url: &str) -> String {
    format!("\n\n🔐 Link masuk dashboard (berlaku 10 menit, sekali pakai):\n{url}")
}

const NO_CATEGORY: &str = "Tanpa kategori";

fn category_name(tx: &TxView) -> &str {
    tx.category
        .as_ref()
        .map(|c| c.name.as_str())
        .unwrap_or(NO_CATEGORY)
}

fn icon(tx: &TxView) -> &str {
    tx.category
        .as_ref()
        .map(|c| c.icon.as_str())
        .unwrap_or("❔")
}

fn title(tx: &TxView) -> &str {
    if tx.note.is_empty() {
        category_name(tx)
    } else {
        tx.note.as_str()
    }
}

fn code(tx: &TxView) -> String {
    tx.short_id.to_uppercase()
}

/// `{icon} {title} · {Rp} ({kategori})`, used by undo/hapus/edit/delete.
pub fn compact_line(tx: &TxView) -> String {
    format!(
        "{} {} · {} ({})",
        icon(tx),
        title(tx),
        format_rupiah(tx.amount),
        category_name(tx)
    )
}

/// `"✅ Pengeluaran tercatat"` / `"✅ Pemasukan tercatat"`.
pub fn recorded_header(kind: TxKind) -> &'static str {
    match kind {
        TxKind::Expense => "✅ Pengeluaran tercatat",
        TxKind::Income => "✅ Pemasukan tercatat",
    }
}

/// Header line followed by the optional group line (`"\n📁 Dicatat di grup X"`).
fn head(header: &str, shared_group: Option<&str>) -> String {
    format!("{header}{}", group_line(shared_group))
}

/// Single-transaction card. `today` is today's total for the transaction's
/// kind; when `None` the "hari ini" line is left out.
pub fn card(header: &str, shared_group: Option<&str>, tx: &TxView, today: Option<i64>) -> String {
    let (direction, today_label) = match tx.kind {
        TxKind::Expense => ("dari", "Pengeluaran hari ini"),
        TxKind::Income => ("masuk ke", "Pemasukan hari ini"),
    };
    let today_line = today
        .map(|t| format!("{today_label}: {}\n", format_rupiah(t)))
        .unwrap_or_default();
    format!(
        "{}\n\n{} {}\n{}\n{} · {direction} {}\n\n{today_line}Kode: {}",
        head(header, shared_group),
        icon(tx),
        title(tx),
        format_rupiah(tx.amount),
        category_name(tx),
        tx.wallet.name,
        code(tx)
    )
}

pub fn recorded(
    txs: &[TxView],
    today_income: i64,
    today_expense: i64,
    shared_group: Option<&str>,
) -> String {
    if let [one] = txs {
        let today = match one.kind {
            TxKind::Expense => today_expense,
            TxKind::Income => today_income,
        };
        return card(recorded_header(one.kind), shared_group, one, Some(today));
    }
    let items: Vec<String> = txs
        .iter()
        .map(|t| {
            format!(
                "{} {} · {}\n   {} · {}",
                icon(t),
                title(t),
                format_rupiah(t.amount),
                category_name(t),
                t.wallet.name
            )
        })
        .collect();
    let mut today = String::new();
    if txs.iter().any(|t| t.kind == TxKind::Income) {
        today.push_str(&format!(
            "Pemasukan hari ini: {}\n",
            format_rupiah(today_income)
        ));
    }
    today.push_str(&format!(
        "Pengeluaran hari ini: {}",
        format_rupiah(today_expense)
    ));
    let codes: Vec<String> = txs.iter().map(code).collect();
    format!(
        "{}\n\n{}\n\n{today}\nKode: {}",
        head(
            &format!("✅ {} transaksi tercatat", txs.len()),
            shared_group
        ),
        items.join("\n"),
        codes.join(", ")
    )
}

/// The category question for a transaction that is not stored yet.
pub fn category_prompt(shared_group: Option<&str>, note: &str, amount: i64) -> String {
    let title = if note.is_empty() {
        "(tanpa catatan)"
    } else {
        note
    };
    format!(
        "{}\n\n🧾 {title} · {}\n\nPilih salah satu di bawah 👇",
        head("Transaksi ini masuk kategori apa?", shared_group),
        format_rupiah(amount)
    )
}

/// Question appended to the card after choosing a category.
pub fn keyword_question(card: &str, keyword: &str, category: &str) -> String {
    format!("{card}\n\nMau aku ingat? Lain kali \"{keyword}\" otomatis masuk {category}.")
}

pub fn keyword_learned(card: &str, keyword: &str, category: &str) -> String {
    format!("{card}\n\n🧠 Siap! Mulai sekarang \"{keyword}\" otomatis masuk {category}.")
}

pub fn not_found(code: &str) -> String {
    format!(
        "Transaksi dengan kode {} tidak ditemukan. Cek kodenya di pesan konfirmasi transaksi.",
        code.to_uppercase()
    )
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
pub fn skipped_line(raws: &[String]) -> String {
    if raws.is_empty() {
        return String::new();
    }
    format!(
        "\n\n⚠️ Belum dicatat karena tidak ada nominal: {}",
        raws.join(", ")
    )
}

/// `"\n📁 Dicatat di grup <name>"` for a shared group, empty for the Personal group.
pub fn group_line(shared_group: Option<&str>) -> String {
    shared_group
        .map(|name| format!("\n📁 Dicatat di grup {name}"))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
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
            recorded(&[coffee()], 5_000, 40_000, None),
            "✅ Pengeluaran tercatat\n\n🍜 Kopi\nRp25.000\nMakanan & Minuman · dari Tunai\n\nPengeluaran hari ini: Rp40.000\nKode: KYS03"
        );
    }

    #[test]
    fn single_income_in_shared_group() {
        let t = tx(TxKind::Income, "", 5_000_000, Some(("💰", "Gaji")), "ab123");
        assert_eq!(
            recorded(&[t], 5_000_000, 0, Some("Keluarga")),
            "✅ Pemasukan tercatat\n📁 Dicatat di grup Keluarga\n\n💰 Gaji\nRp5.000.000\nGaji · masuk ke Tunai\n\nPemasukan hari ini: Rp5.000.000\nKode: AB123"
        );
    }

    #[test]
    fn multiple_items_with_codes() {
        let income = tx(TxKind::Income, "Gaji", 1_000, Some(("💰", "Gaji")), "bbb22");
        assert_eq!(
            recorded(&[coffee(), income], 1_000, 25_000, None),
            "✅ 2 transaksi tercatat\n\n🍜 Kopi · Rp25.000\n   Makanan & Minuman · Tunai\n💰 Gaji · Rp1.000\n   Gaji · Tunai\n\nPemasukan hari ini: Rp1.000\nPengeluaran hari ini: Rp25.000\nKode: KYS03, BBB22"
        );
        let two = recorded(&[coffee(), coffee()], 0, 50_000, None);
        assert!(!two.contains("Pemasukan hari ini"));
        assert!(two.ends_with("Kode: KYS03, KYS03"));
    }

    #[test]
    fn compact_line_format() {
        assert_eq!(
            compact_line(&coffee()),
            "🍜 Kopi · Rp25.000 (Makanan & Minuman)"
        );
    }

    #[test]
    fn uncategorised_uses_question_mark() {
        let t = tx(TxKind::Expense, "", 1_000, None, "zz999");
        assert_eq!(
            compact_line(&t),
            "❔ Tanpa kategori · Rp1.000 (Tanpa kategori)"
        );
        assert!(card("H", None, &t, None)
            .starts_with("H\n\n❔ Tanpa kategori\nRp1.000\nTanpa kategori · dari Tunai"));
    }

    #[test]
    fn card_without_today_and_prompt() {
        assert_eq!(
            card("✅ Kategori diperbarui", None, &coffee(), None),
            "✅ Kategori diperbarui\n\n🍜 Kopi\nRp25.000\nMakanan & Minuman · dari Tunai\n\nKode: KYS03"
        );
        assert_eq!(
            category_prompt(None, "", 18_000),
            "Transaksi ini masuk kategori apa?\n\n🧾 (tanpa catatan) · Rp18.000\n\nPilih salah satu di bawah 👇"
        );
    }

    #[test]
    fn signed_and_skipped() {
        assert_eq!(signed_rupiah(5_000), "+Rp5.000");
        assert_eq!(signed_rupiah(-5_000), "-Rp5.000");
        assert_eq!(signed_rupiah(0), "Rp0");
        assert_eq!(
            skipped_line(&["a".into(), "b".into()]),
            "\n\n⚠️ Belum dicatat karena tidak ada nominal: a, b"
        );
    }
}
