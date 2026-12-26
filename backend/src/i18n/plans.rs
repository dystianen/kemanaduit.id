//! Bot texts for savings goals and debts (`/target`, `/nabung`, `/hutang`, …).

use super::Lang;

fn pick(lang: Lang, id: String, en: String) -> String {
    match lang {
        Lang::Id => id,
        Lang::En => en,
    }
}

pub fn no_goals(lang: Lang) -> String {
    pick(
        lang,
        "Belum ada target tabungan.\n\
Buat dengan: /target liburan 5jt\n\
Lalu isi dengan: /nabung liburan 500rb"
            .into(),
        "No savings goals yet.\n\
Create one with: /goal holiday 5m\n\
Then add to it with: /save holiday 500k"
            .into(),
    )
}

pub fn goals_title(lang: Lang, group: &str) -> String {
    pick(
        lang,
        format!("🎯 Target tabungan ({group})"),
        format!("🎯 Savings goals ({group})"),
    )
}

/// `🏝️ Liburan: Rp1.500.000 / Rp5.000.000 (30%)` with an optional deadline line.
pub fn goal_line(
    lang: Lang,
    icon: &str,
    name: &str,
    saved: &str,
    target: &str,
    pct: i64,
    deadline: Option<&str>,
) -> String {
    let done = pct >= 100;
    let mark = if done { "✅" } else { icon };
    let mut s = format!("{mark} {name}\n   {saved} / {target} ({pct}%)");
    if let (Some(d), false) = (deadline, done) {
        s.push_str(&pick(lang, format!(", sampai {d}"), format!(", by {d}")));
    }
    s
}

pub fn goal_usage(lang: Lang) -> String {
    pick(
        lang,
        "Format: /target NAMA NOMINAL\nContoh: /target liburan bali 5jt".into(),
        "Format: /goal NAME AMOUNT\nExample: /goal bali trip 5m".into(),
    )
}

pub fn deposit_usage(lang: Lang, withdraw: bool) -> String {
    match (lang, withdraw) {
        (Lang::Id, false) => {
            "Format: /nabung NAMA_TARGET NOMINAL\nContoh: /nabung liburan 500rb".into()
        }
        (Lang::Id, true) => {
            "Format: /ambil NAMA_TARGET NOMINAL\nContoh: /ambil liburan 200rb".into()
        }
        (Lang::En, false) => "Format: /save GOAL_NAME AMOUNT\nExample: /save holiday 500k".into(),
        (Lang::En, true) => {
            "Format: /withdraw GOAL_NAME AMOUNT\nExample: /withdraw holiday 200k".into()
        }
    }
}

pub fn goal_created(lang: Lang, name: &str, target: &str) -> String {
    pick(
        lang,
        format!("🎯 Target \"{name}\" dibuat: {target}.\nIsi dengan: /nabung {name} 100rb"),
        format!("🎯 Goal \"{name}\" created: {target}.\nAdd to it with: /save {name} 100k"),
    )
}

pub fn goal_target_changed(lang: Lang, name: &str, target: &str) -> String {
    pick(
        lang,
        format!("✅ Target \"{name}\" diubah ke {target}."),
        format!("✅ Goal \"{name}\" changed to {target}."),
    )
}

pub fn goal_not_found(lang: Lang, name: &str) -> String {
    pick(
        lang,
        format!("Target \"{name}\" tidak ditemukan. Lihat daftarnya: /target"),
        format!("Goal \"{name}\" not found. See your goals: /goal"),
    )
}

pub fn deposited(
    lang: Lang,
    amount: &str,
    name: &str,
    saved: &str,
    target: &str,
    pct: i64,
) -> String {
    pick(
        lang,
        format!("💰 {amount} masuk ke \"{name}\".\nTerkumpul {saved} dari {target} ({pct}%)."),
        format!("💰 {amount} added to \"{name}\".\nSaved {saved} of {target} ({pct}%)."),
    )
}

pub fn withdrawn(
    lang: Lang,
    amount: &str,
    name: &str,
    saved: &str,
    target: &str,
    pct: i64,
) -> String {
    pick(
        lang,
        format!("↩️ {amount} diambil dari \"{name}\".\nTersisa {saved} dari {target} ({pct}%)."),
        format!("↩️ {amount} taken from \"{name}\".\n{saved} of {target} left ({pct}%)."),
    )
}

pub fn goal_reached(lang: Lang, name: &str) -> String {
    pick(
        lang,
        format!("\n\n🎉 Selamat! Target \"{name}\" tercapai!"),
        format!("\n\n🎉 Congrats! You reached \"{name}\"!"),
    )
}

pub fn no_debts(lang: Lang) -> String {
    pick(
        lang,
        "Tidak ada hutang-piutang yang belum lunas. 👍\n\
\n\
Catat dengan:\n\
/piutang andi 100rb (andi pinjam ke kamu)\n\
/hutang budi 50rb (kamu pinjam ke budi)"
            .into(),
        "No open debts. 👍\n\
\n\
Record one with:\n\
/lent andi 100k (andi borrowed from you)\n\
/owe budi 50k (you borrowed from budi)"
            .into(),
    )
}

pub fn debts_title(lang: Lang, group: &str) -> String {
    pick(
        lang,
        format!("🤝 Hutang-piutang ({group})"),
        format!("🤝 Debts ({group})"),
    )
}

pub fn owed_to_you_header(lang: Lang, total: &str) -> String {
    pick(
        lang,
        format!("Piutang (orang lain ke kamu): {total}"),
        format!("Owed to you: {total}"),
    )
}

pub fn you_owe_header(lang: Lang, total: &str) -> String {
    pick(
        lang,
        format!("Hutang (kamu ke orang lain): {total}"),
        format!("You owe: {total}"),
    )
}

pub fn debt_line(
    lang: Lang,
    person: &str,
    remaining: &str,
    note: &str,
    due: Option<&str>,
) -> String {
    let mut s = format!("• {person}: {remaining}");
    if !note.is_empty() {
        s.push_str(&format!(" ({note})"));
    }
    if let Some(d) = due {
        s.push_str(&pick(
            lang,
            format!(", jatuh tempo {d}"),
            format!(", due {d}"),
        ));
    }
    s
}

pub fn debts_footer(lang: Lang) -> String {
    pick(
        lang,
        "Sudah dibayar? /bayar NAMA NOMINAL, atau /bayar NAMA untuk melunasi.".into(),
        "Paid back? /paid NAME AMOUNT, or /paid NAME to settle it all.".into(),
    )
}

pub fn debt_usage(lang: Lang, lent: bool) -> String {
    match (lang, lent) {
        (Lang::Id, true) => "Format: /piutang NAMA NOMINAL [catatan]\n\
Contoh: /piutang andi 100rb makan siang\n\
Sebut nama kantong supaya saldonya ikut berkurang: /piutang andi 100rb bca"
            .into(),
        (Lang::Id, false) => "Format: /hutang NAMA NOMINAL [catatan]\n\
Contoh: /hutang budi 50rb bensin\n\
Sebut nama kantong supaya saldonya ikut bertambah: /hutang budi 50rb tunai"
            .into(),
        (Lang::En, true) => "Format: /lent NAME AMOUNT [note]\n\
Example: /lent andi 100k lunch\n\
Name a wallet to take the money out of it: /lent andi 100k bca"
            .into(),
        (Lang::En, false) => "Format: /owe NAME AMOUNT [note]\n\
Example: /owe budi 50k fuel\n\
Name a wallet to put the money in it: /owe budi 50k cash"
            .into(),
    }
}

pub fn debt_recorded(lang: Lang, lent: bool, person: &str, amount: &str, total: &str) -> String {
    match (lang, lent) {
        (Lang::Id, true) => format!(
            "📒 Dicatat: {person} pinjam {amount} ke kamu.\nTotal piutang ke {person}: {total}.\nKalau sudah dibayar: /bayar {person}"
        ),
        (Lang::Id, false) => format!(
            "📒 Dicatat: kamu pinjam {amount} ke {person}.\nTotal hutang ke {person}: {total}.\nKalau sudah dibayar: /bayar {person}"
        ),
        (Lang::En, true) => format!(
            "📒 Recorded: {person} borrowed {amount} from you.\n{person} owes you {total} in total.\nWhen paid back: /paid {person}"
        ),
        (Lang::En, false) => format!(
            "📒 Recorded: you borrowed {amount} from {person}.\nYou owe {person} {total} in total.\nWhen paid back: /paid {person}"
        ),
    }
}

pub fn pay_usage(lang: Lang) -> String {
    pick(
        lang,
        "Format: /bayar NAMA [NOMINAL] [kantong]\n\
Contoh: /bayar andi 50rb, atau /bayar andi untuk melunasi semuanya.\n\
Cicilan dicatat di kantong utama; sebut kantong lain kalau perlu: /bayar andi 50rb bca"
            .into(),
        "Format: /paid NAME [AMOUNT] [wallet]\n\
Example: /paid andi 50k, or /paid andi to settle it all.\n\
Payments go to the default wallet; name another one if needed: /paid andi 50k bca"
            .into(),
    )
}

pub fn no_open_debt(lang: Lang, person: &str) -> String {
    pick(
        lang,
        format!("Tidak ada hutang-piutang yang belum lunas dengan \"{person}\". Lihat daftarnya: /hutang"),
        format!("No open debts with \"{person}\". See the list: /debts"),
    )
}

pub fn pay_too_much(lang: Lang, person: &str, total: &str) -> String {
    pick(
        lang,
        format!("Sisa hutang-piutang dengan {person} cuma {total}. Kirim /bayar {person} untuk melunasi."),
        format!("Only {total} is left with {person}. Send /paid {person} to settle it."),
    )
}

pub fn paid(lang: Lang, person: &str, amount: &str, left: &str) -> String {
    pick(
        lang,
        format!("✅ Pembayaran {amount} dengan {person} dicatat. Sisa: {left}."),
        format!("✅ Payment of {amount} with {person} recorded. Left: {left}."),
    )
}

pub fn settled(lang: Lang, person: &str, amount: &str) -> String {
    pick(
        lang,
        format!("🎉 Lunas! Pembayaran {amount} dengan {person} dicatat."),
        format!("🎉 Settled! Payment of {amount} with {person} recorded."),
    )
}

/// Extra line: the money was recorded in this wallet too.
pub fn in_wallet(lang: Lang, wallet: &str) -> String {
    pick(
        lang,
        format!("💼 Tercatat di kantong {wallet}."),
        format!("💼 Recorded in the {wallet} wallet."),
    )
}

// ---- Transfers between wallets ----------------------------------------------------------

/// Note of the expense recorded for a transfer's admin fee.
pub fn fee_note(lang: Lang) -> String {
    pick(lang, "Biaya admin transfer".into(), "Transfer fee".into())
}

pub fn transfer_usage(lang: Lang) -> String {
    pick(
        lang,
        "Format: /transfer NOMINAL dari KANTONG ke KANTONG [admin BIAYA]\n\
Contoh:\n\
/transfer 500rb dari bca ke gopay\n\
/transfer 1jt bca ke mandiri admin 2500\n\
tarik tunai 300rb bca"
            .into(),
        "Format: /transfer AMOUNT from WALLET to WALLET [fee AMOUNT]\n\
Examples:\n\
/transfer 500k from bca to gopay\n\
/transfer 1m bca to mandiri fee 2500"
            .into(),
    )
}

/// `🔁 Transfer tercatat\nBCA → GoPay: Rp500.000` plus fee and balances.
pub fn transfer_recorded(
    lang: Lang,
    from: &str,
    to: &str,
    amount: &str,
    fee: Option<&str>,
    balances: &str,
) -> String {
    let fee_line = |label: &str| fee.map(|f| format!("\n{label}: {f}")).unwrap_or_default();
    pick(
        lang,
        format!(
            "🔁 Transfer tercatat\n{from} → {to}: {amount}{}\n\n{balances}\n\nSalah? Hapus di menu Kantong pada dashboard.",
            fee_line("Biaya admin")
        ),
        format!(
            "🔁 Transfer recorded\n{from} → {to}: {amount}{}\n\n{balances}\n\nWrong? Delete it under Wallets on the dashboard.",
            fee_line("Fee")
        ),
    )
}

pub fn balance_line(lang: Lang, wallet: &str, balance: &str) -> String {
    pick(
        lang,
        format!("Saldo {wallet}: {balance}"),
        format!("{wallet} balance: {balance}"),
    )
}

/// Note of the transfer behind a deposit/withdrawal of a dedicated savings wallet.
pub fn savings_transfer_note(lang: Lang, goal: &str, withdraw: bool) -> String {
    match (lang, withdraw) {
        (Lang::Id, false) => format!("Nabung: {goal}"),
        (Lang::Id, true) => format!("Ambil tabungan: {goal}"),
        (Lang::En, false) => format!("Savings: {goal}"),
        (Lang::En, true) => format!("Savings withdrawal: {goal}"),
    }
}
