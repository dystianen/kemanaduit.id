use crate::{domain::transactions::TxView, util::format_rupiah};

pub const HELP_TEXT: &str = "✦ Northstar · catat keuangan lewat chat\n\nCara pakai:\n\
Ketik transaksi kapan saja, contohnya:\n\
• kopi 18rb\n\
• makan siang 25 ribu pake gopay\n\
• +5jt gaji\n\
\n\
Perintah:\n\
/start - mulai / buat akun\n\
/dashboard - link login dashboard\n\
/saldo - saldo per kantong\n\
/hari - ringkasan hari ini\n\
/minggu - ringkasan minggu ini\n\
/bulan - ringkasan bulan ini\n\
/undo - hapus transaksi terakhirmu\n\
/hapus <id> - hapus transaksi\n\
/edit <id> <teks> - ubah transaksi\n\
/grup - ganti grup aktif\n\
/help - bantuan ini";

pub const NO_AMOUNT: &str =
    "Aku belum nangkep nominalnya 🤔\nContoh: kopi 18rb, makan siang 25 ribu, +5jt gaji";

pub fn tx_line(tx: &TxView) -> String {
    let category = tx
        .category
        .as_ref()
        .map(|c| c.name.as_str())
        .unwrap_or("Tanpa kategori");
    let title = if tx.note.is_empty() {
        category
    } else {
        tx.note.as_str()
    };
    format!(
        "{title} — {} · {category} · 💼 {} [#{}]",
        format_rupiah(tx.amount),
        tx.wallet.name,
        tx.short_id
    )
}

pub fn recorded(txs: &[TxView], today_expense: i64) -> String {
    let total = format!(
        "Total pengeluaran hari ini: {}",
        format_rupiah(today_expense)
    );
    match txs {
        [one] => format!("✅ {}\n{total}", tx_line(one)),
        many => {
            let lines: Vec<String> = many.iter().map(|t| format!("• {}", tx_line(t))).collect();
            format!(
                "✅ {} transaksi dicatat\n{}\n{total}",
                many.len(),
                lines.join("\n")
            )
        }
    }
}

/// `"\nDilewati (tanpa nominal): a, b"`, or empty when nothing was skipped.
pub fn skipped_line(raws: &[String]) -> String {
    if raws.is_empty() {
        return String::new();
    }
    format!("\nDilewati (tanpa nominal): {}", raws.join(", "))
}

/// `"\n📁 Grup: <name>"` for a shared group, empty for the Personal group.
pub fn group_line(shared_group: Option<&str>) -> String {
    shared_group
        .map(|name| format!("\n📁 Grup: {name}"))
        .unwrap_or_default()
}
