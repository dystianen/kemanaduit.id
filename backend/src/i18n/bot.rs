//! Telegram bot texts. Fixed strings are [`Text`] variants; texts with
//! parameters are functions taking [`Lang`]. Layout lives in
//! `telegram::format`.

use super::Lang;

/// Fixed bot strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    Help,
    NoAmount,
    NeedStart,
    WelcomeTail,
    DashboardIntro,
    DashboardButton,
    MessageNotFound,
    TxNotFound,
    NoCategoriesForKind,
    CategoryUnusable,
    CategoryUpdated,
    CategoryNotFound,
    ThisCategory,
    TxDeleted,
    TxUpdated,
    LastTxUndone,
    NothingToUndo,
    BtnChangeCategory,
    BtnDelete,
    BtnRemember,
    BtnDontRemember,
    PromptExpired,
    RecordedExpense,
    RecordedIncome,
    NoCategory,
    NoNote,
    CategoryQuestion,
    PickBelow,
    FromWallet,
    IntoWallet,
    ExpenseToday,
    IncomeToday,
    Code,
    Income,
    Expense,
    Net,
    TopExpenses,
    NoTxInPeriod,
    GroupNotFound,
    GroupSwitched,
    PaydayInvalid,
    LanguageName,
    LanguageSet,
    ChooseLanguage,
}

impl Text {
    pub fn get(self, lang: Lang) -> &'static str {
        let (id, en) = match self {
            Text::Help => (HELP_ID, HELP_EN),
            Text::NoAmount => (
                "Aku belum menemukan nominalnya 🤔\n\
Tulis nama dan jumlahnya, contohnya:\n\
• kopi 18rb\n\
• makan siang 25 ribu pakai gopay\n\
• +5jt gaji (pemasukan)",
                "I couldn't find an amount 🤔\n\
Send a name and an amount, for example:\n\
• coffee 18k\n\
• lunch 25k with gopay\n\
• +5m salary (income)",
            ),
            Text::NeedStart => (
                "Halo! Ketik /start dulu supaya akunmu dibuat.",
                "Hi! Type /start first to create your account.",
            ),
            Text::WelcomeTail => (
                "Selamat datang di Northstar. Di sini kamu cukup chat untuk mencatat keuangan.\n\
\n\
Coba kirim:\n\
• kopi 18rb\n\
• makan siang 25rb pakai gopay\n\
• +5jt gaji\n\
\n\
Ketik /help untuk melihat semua perintah.",
                "Welcome to Northstar. Just chat with me to keep track of your money.\n\
\n\
Try sending:\n\
• coffee 18k\n\
• lunch 25k with gopay\n\
• +5m salary\n\
\n\
Type /help to see all commands.",
            ),
            Text::DashboardIntro => (
                "Ini link untuk membuka dashboard kamu.",
                "Here's your link to open the dashboard.",
            ),
            Text::DashboardButton => ("Buka dashboard", "Open dashboard"),
            Text::MessageNotFound => ("Pesan tidak ditemukan", "Message not found"),
            Text::TxNotFound => ("Transaksi tidak ditemukan", "Transaction not found"),
            Text::NoCategoriesForKind => (
                "Belum ada kategori untuk jenis transaksi ini",
                "There are no categories for this type of transaction yet",
            ),
            Text::CategoryUnusable => (
                "Kategori itu tidak bisa dipakai",
                "That category can't be used",
            ),
            Text::CategoryUpdated => ("✅ Kategori diperbarui", "✅ Category updated"),
            Text::CategoryNotFound => ("Kategori tidak ditemukan", "Category not found"),
            Text::ThisCategory => ("kategori ini", "this category"),
            Text::TxDeleted => ("🗑 Transaksi dihapus", "🗑 Transaction deleted"),
            Text::TxUpdated => ("✏️ Transaksi diperbarui", "✏️ Transaction updated"),
            Text::LastTxUndone => (
                "↩️ Transaksi terakhir dibatalkan",
                "↩️ Last transaction undone",
            ),
            Text::NothingToUndo => (
                "Belum ada transaksi yang bisa dibatalkan.",
                "There's nothing to undo yet.",
            ),
            Text::BtnChangeCategory => ("✏️ Ganti kategori", "✏️ Change category"),
            Text::BtnDelete => ("🗑 Hapus", "🗑 Delete"),
            Text::BtnRemember => ("Ya, ingat", "Yes, remember"),
            Text::BtnDontRemember => ("Tidak usah", "No thanks"),
            Text::PromptExpired => (
                "Pertanyaan ini sudah kedaluwarsa. Kirim ulang transaksinya ya.",
                "This question has expired. Please send the transaction again.",
            ),
            Text::RecordedExpense => ("✅ Pengeluaran tercatat", "✅ Expense recorded"),
            Text::RecordedIncome => ("✅ Pemasukan tercatat", "✅ Income recorded"),
            Text::NoCategory => ("Tanpa kategori", "Uncategorized"),
            Text::NoNote => ("(tanpa catatan)", "(no note)"),
            Text::CategoryQuestion => (
                "Transaksi ini masuk kategori apa?",
                "Which category does this go in?",
            ),
            Text::PickBelow => ("Pilih salah satu di bawah 👇", "Pick one below 👇"),
            Text::FromWallet => ("dari", "from"),
            Text::IntoWallet => ("masuk ke", "into"),
            Text::ExpenseToday => ("Pengeluaran hari ini", "Spent today"),
            Text::IncomeToday => ("Pemasukan hari ini", "Income today"),
            Text::Code => ("Kode", "Code"),
            Text::Income => ("Pemasukan", "Income"),
            Text::Expense => ("Pengeluaran", "Expenses"),
            Text::Net => ("Selisih", "Net"),
            Text::TopExpenses => ("Pengeluaran terbesar", "Top expenses"),
            Text::NoTxInPeriod => (
                "Belum ada transaksi di periode ini.",
                "No transactions in this period yet.",
            ),
            Text::GroupNotFound => ("Grup tidak ditemukan", "Group not found"),
            Text::GroupSwitched => ("Grup diganti", "Group switched"),
            Text::PaydayInvalid => (
                "Tanggal harus 1–31, atau tulis: /gajian akhir",
                "The day must be 1–31, or type: /payday end",
            ),
            Text::LanguageName => ("Bahasa Indonesia", "English"),
            Text::LanguageSet => (
                "✅ Bahasa diganti ke Bahasa Indonesia.",
                "✅ Language set to English.",
            ),
            Text::ChooseLanguage => ("Pilih bahasa:", "Choose a language:"),
        };
        match lang {
            Lang::Id => id,
            Lang::En => en,
        }
    }
}

const HELP_ID: &str = "✦ Northstar, asisten pencatat keuanganmu\n\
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
/bahasa: ganti bahasa (Indonesia / English)\n\
/dashboard: buka dashboard";

const HELP_EN: &str = "✦ Northstar, your money-tracking assistant\n\
\n\
How to record\n\
Send a name and an amount, for example:\n\
• coffee 18k\n\
• lunch 25k with gopay\n\
• coffee 18k, parking 5k (several at once)\n\
• +5m salary (income)\n\
\n\
Summaries\n\
/today, /week, /month: money summary\n\
/balance: balance of each wallet\n\
\n\
Change entries\n\
/undo: undo the last transaction\n\
/delete CODE: delete a transaction\n\
/edit CODE 30k: change the amount\n\
/edit CODE iced latte: change the note\n\
\n\
More\n\
/group: switch group (personal or family)\n\
/payday 25: set the day your monthly period starts\n\
/language: change language (English / Indonesia)\n\
/dashboard: open the dashboard";

pub fn welcome_new(lang: Lang, name: &str) -> String {
    let tail = Text::WelcomeTail.get(lang);
    match lang {
        Lang::Id => format!("Halo, {name}! 👋\n{tail}"),
        Lang::En => format!("Hi, {name}! 👋\n{tail}"),
    }
}

pub fn welcome_back(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Id => format!(
            "Halo lagi, {name}! 👋\nKirim transaksi kapan saja, misalnya: makan siang 25rb."
        ),
        Lang::En => {
            format!("Welcome back, {name}! 👋\nSend a transaction any time, e.g. lunch 25k.")
        }
    }
}

pub fn dashboard_link_suffix(lang: Lang, url: &str) -> String {
    match lang {
        Lang::Id => format!("\n\n🔐 Link masuk dashboard (berlaku 10 menit, sekali pakai):\n{url}"),
        Lang::En => {
            format!("\n\n🔐 Dashboard sign-in link (valid for 10 minutes, single use):\n{url}")
        }
    }
}

pub fn n_recorded(lang: Lang, n: usize) -> String {
    match lang {
        Lang::Id => format!("✅ {n} transaksi tercatat"),
        Lang::En => format!("✅ {n} transactions recorded"),
    }
}

pub fn keyword_question(lang: Lang, keyword: &str, category: &str) -> String {
    match lang {
        Lang::Id => {
            format!("Mau aku ingat? Lain kali \"{keyword}\" otomatis masuk {category}.")
        }
        Lang::En => format!(
            "Want me to remember? Next time \"{keyword}\" will go to {category} automatically."
        ),
    }
}

pub fn keyword_learned(lang: Lang, keyword: &str, category: &str) -> String {
    match lang {
        Lang::Id => format!("🧠 Siap! Mulai sekarang \"{keyword}\" otomatis masuk {category}."),
        Lang::En => {
            format!("🧠 Got it! From now on \"{keyword}\" goes to {category} automatically.")
        }
    }
}

pub fn tx_code_not_found(lang: Lang, code: &str) -> String {
    match lang {
        Lang::Id => format!(
            "Transaksi dengan kode {code} tidak ditemukan. Cek kodenya di pesan konfirmasi transaksi."
        ),
        Lang::En => format!(
            "No transaction found with code {code}. You'll find the code in the confirmation message."
        ),
    }
}

pub fn skipped(lang: Lang, items: &str) -> String {
    match lang {
        Lang::Id => format!("\n\n⚠️ Belum dicatat karena tidak ada nominal: {items}"),
        Lang::En => format!("\n\n⚠️ Not recorded because there's no amount: {items}"),
    }
}

pub fn group_line(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Id => format!("\n📁 Dicatat di grup {name}"),
        Lang::En => format!("\n📁 Recorded in group {name}"),
    }
}

pub fn balances_title(lang: Lang, group: &str) -> String {
    match lang {
        Lang::Id => format!("👛 Saldo kantong ({group})"),
        Lang::En => format!("👛 Wallet balances ({group})"),
    }
}

/// Which period a summary covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummarySpan {
    Today,
    ThisWeek,
    ThisMonth,
}

pub fn summary_title(lang: Lang, span: SummarySpan) -> &'static str {
    match (lang, span) {
        (Lang::Id, SummarySpan::Today) => "📊 Ringkasan hari ini",
        (Lang::Id, SummarySpan::ThisWeek) => "📊 Ringkasan minggu ini",
        (Lang::Id, SummarySpan::ThisMonth) => "📊 Ringkasan bulan ini",
        (Lang::En, SummarySpan::Today) => "📊 Today's summary",
        (Lang::En, SummarySpan::ThisWeek) => "📊 This week's summary",
        (Lang::En, SummarySpan::ThisMonth) => "📊 This month's summary",
    }
}

pub fn group_picker(lang: Lang, active: &str) -> String {
    match lang {
        Lang::Id => format!("Kamu sedang mencatat di grup: {active}\nPilih grup tujuan:"),
        Lang::En => format!("You're recording in group: {active}\nChoose a group:"),
    }
}

pub fn group_switched(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Id => format!("✅ Sekarang mencatat di grup {name}"),
        Lang::En => format!("✅ Now recording in group {name}"),
    }
}

/// "tanggal 25" / "akhir bulan"; "the 25th" / "the end of the month".
fn payday_when(lang: Lang, day: i16) -> String {
    match (lang, day) {
        (Lang::Id, 31) => "akhir bulan".to_string(),
        (Lang::Id, d) => format!("tanggal {d}"),
        (Lang::En, 31) => "the end of the month".to_string(),
        (Lang::En, d) => format!("the {}", ordinal(d)),
    }
}

/// 1st, 2nd, 3rd, 4th, 11th, 21st, …
pub fn ordinal(n: i16) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

pub fn payday_show(lang: Lang, day: i16, range: &str) -> String {
    let when = payday_when(lang, day);
    match lang {
        Lang::Id => format!(
            "📅 Siklus bulananmu mulai {when}\nPeriode berjalan: {range}\n\nUbah dengan: /gajian 25 atau /gajian akhir"
        ),
        Lang::En => format!(
            "📅 Your monthly cycle starts on {when}\nCurrent period: {range}\n\nChange it with: /payday 25 or /payday end"
        ),
    }
}

pub fn payday_set(lang: Lang, day: i16, range: &str) -> String {
    let when = payday_when(lang, day);
    match lang {
        Lang::Id => {
            format!("✅ Siklus bulanan sekarang mulai {when}.\nPeriode berjalan: {range}")
        }
        Lang::En => format!("✅ Your monthly cycle now starts on {when}.\nCurrent period: {range}"),
    }
}

pub fn language_current(lang: Lang) -> String {
    let name = Text::LanguageName.get(lang);
    let choose = Text::ChooseLanguage.get(lang);
    match lang {
        Lang::Id => format!("🌐 Bahasa saat ini: {name}\n{choose}"),
        Lang::En => format!("🌐 Current language: {name}\n{choose}"),
    }
}

/// Inline button label for a language (always in that language).
pub fn language_button(lang: Lang) -> &'static str {
    match lang {
        Lang::Id => "🇮🇩 Bahasa Indonesia",
        Lang::En => "🇬🇧 English",
    }
}

/// Short month names for bot dates (`01 Des` / `01 Dec`).
pub fn month_short(lang: Lang, month0: usize) -> &'static str {
    const ID: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ];
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let table = match lang {
        Lang::Id => &ID,
        Lang::En => &EN,
    };
    table[month0 % 12]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinals() {
        let got: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 31]
            .into_iter()
            .map(ordinal)
            .collect();
        assert_eq!(
            got,
            ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd", "31st"]
        );
    }

    #[test]
    fn help_lists_language_aliases() {
        let id = Text::Help.get(Lang::Id);
        assert!(id.contains("/saldo") && id.contains("/bahasa") && id.contains("/gajian"));
        assert!(!id.contains("/balance"));
        let en = Text::Help.get(Lang::En);
        for c in [
            "/balance",
            "/today",
            "/week",
            "/month",
            "/delete",
            "/payday",
            "/group",
            "/language",
        ] {
            assert!(en.contains(c), "{c}");
        }
        assert!(!en.contains("/saldo"));
    }

    #[test]
    fn months() {
        assert_eq!(month_short(Lang::Id, 11), "Des");
        assert_eq!(month_short(Lang::En, 11), "Dec");
        assert_eq!(month_short(Lang::En, 4), "May");
    }
}
