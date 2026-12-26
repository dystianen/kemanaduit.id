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
    BtnChangeWallet,
    BtnDelete,
    OnlyOneWallet,
    WalletUnusable,
    WalletUpdated,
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
    ReminderNudge,
    ReminderInvalid,
    NoBudgets,
    BudgetUsage,
    BudgetNotExpense,
    WeeklyTopExpenses,
    ReceiptReading,
    ReceiptOff,
    ReceiptLimit,
    ReceiptFailed,
    ReceiptUnreadable,
    ReceiptTooBig,
    ReceiptHeader,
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
                "Selamat datang di Kemanaduit. Di sini kamu cukup chat untuk mencatat keuangan.\n\
\n\
Coba kirim:\n\
• kopi 18rb\n\
• makan siang 25rb pakai gopay\n\
• +5jt gaji\n\
\n\
Ketik /help untuk melihat semua perintah.\n\
\n\
Sudah punya akun di web (masuk pakai Google)? Buka web → Beranda atau Pengaturan → Hubungkan Telegram, supaya catatan di sini masuk ke akun itu.",
                "Welcome to Kemanaduit. Just chat with me to keep track of your money.\n\
\n\
Try sending:\n\
• coffee 18k\n\
• lunch 25k with gopay\n\
• +5m salary\n\
\n\
Type /help to see all commands.\n\
\n\
Already have an account on the web (signed in with Google)? Open the web → Home or Settings → Connect Telegram, so what you record here goes to that account.",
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
            Text::BtnChangeWallet => ("💼 Ganti kantong", "💼 Change wallet"),
            Text::OnlyOneWallet => (
                "Baru ada satu kantong. Tambah kantong lain di menu Kantong di web.",
                "There's only one wallet. Add another one under Wallets on the web.",
            ),
            Text::WalletUnusable => (
                "Kantong itu sudah tidak ada",
                "That wallet no longer exists",
            ),
            Text::WalletUpdated => ("✅ Kantong diperbarui", "✅ Wallet updated"),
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
            Text::ReminderNudge => (
                "📝 Hari ini belum ada catatan.\n\
Ada pengeluaran yang terlewat? Kirim saja, misalnya: makan malam 35rb\n\
\n\
Atur pengingat: /pengingat",
                "📝 Nothing recorded today yet.\n\
Did you spend anything? Just send it, e.g. dinner 35k\n\
\n\
Reminder settings: /reminder",
            ),
            Text::ReminderInvalid => (
                "Tulis jamnya (0–23), contoh: /pengingat 20\n\
Atau: /pengingat off, /pengingat on, /pengingat mingguan off",
                "Send the hour (0–23), e.g. /reminder 20\n\
Or: /reminder off, /reminder on, /reminder weekly off",
            ),
            Text::NoBudgets => (
                "Belum ada budget.\n\
Atur dengan: /budget makan 2jt\n\
Hapus dengan: /budget makan off",
                "No budgets yet.\n\
Set one with: /budget food 2m\n\
Remove with: /budget food off",
            ),
            Text::BudgetUsage => (
                "Format: /budget KATEGORI NOMINAL\n\
Contoh: /budget makan 2jt\n\
Hapus: /budget makan off",
                "Format: /budget CATEGORY AMOUNT\n\
Example: /budget food 2m\n\
Remove: /budget food off",
            ),
            Text::BudgetNotExpense => (
                "Budget hanya bisa untuk kategori pengeluaran.",
                "Budgets are only for expense categories.",
            ),
            Text::WeeklyTopExpenses => ("Pengeluaran terbesar", "Biggest expenses"),
            Text::ReceiptReading => ("🧾 Membaca struk…", "🧾 Reading the receipt…"),
            Text::ReceiptOff => (
                "Scan struk belum aktif di server ini. Ketik manual saja, misalnya: belanja 48rb",
                "Receipt scanning isn't enabled on this server. Type it instead, e.g. groceries 48k",
            ),
            Text::ReceiptLimit => (
                "Batas scan struk hari ini sudah tercapai (30 per hari). Ketik manual dulu, misalnya: belanja 48rb",
                "You've reached today's receipt scan limit (30 a day). Type it for now, e.g. groceries 48k",
            ),
            Text::ReceiptFailed => (
                "Maaf, struknya gagal dibaca. Coba kirim lagi sebentar lagi, atau ketik manual: belanja 48rb",
                "Sorry, I couldn't read the receipt. Try again in a moment, or type it: groceries 48k",
            ),
            Text::ReceiptUnreadable => (
                "Aku tidak menemukan total belanja di foto ini 🤔\n\
Coba foto lebih dekat dan terang, pastikan bagian TOTAL terlihat. Atau ketik manual: belanja 48rb",
                "I couldn't find a total in this photo 🤔\n\
Try a closer, brighter photo with the TOTAL visible. Or type it: groceries 48k",
            ),
            Text::ReceiptTooBig => (
                "Fotonya terlalu besar (maks. 8 MB). Kirim sebagai foto biasa saja.",
                "That image is too big (max 8 MB). Send it as a regular photo.",
            ),
            Text::ReceiptHeader => ("🧾 Dari struk", "🧾 From your receipt"),
        };
        match lang {
            Lang::Id => id,
            Lang::En => en,
        }
    }
}

// Sent with parse_mode HTML: keep `<`, `>` and `&` out of the plain text.
const HELP_ID: &str = "✦ <b>kemanaduit.id</b> · asisten pencatat keuanganmu

📝 <b>Mencatat</b>
Cukup chat nama dan nominal:
• <code>kopi 18rb</code>
• <code>makan siang 25rb pakai gopay</code> · pilih kantong
• <code>kopi 18rb, parkir 5rb</code> · beberapa sekaligus
• <code>+5jt gaji</code> · tanda + berarti pemasukan
• 📷 foto struk atau bukti transfer · dibaca otomatis
Tiap catatan dapat <b>Kode</b> (ada di balasan bot) untuk diubah atau dihapus.

📊 <b>Ringkasan</b>
/hari · /minggu · /bulan · pemasukan, pengeluaran, kategori terbesar
/saldo · saldo tiap kantong
/insight · ke mana uangmu periode ini; tambah <code>lalu</code> untuk periode lalu

✏️ <b>Ubah catatan</b>
/undo · batalkan catatan terakhir
/edit <code>KODE 30rb</code> · ganti nominal
/edit <code>KODE kopi susu</code> · ganti catatan
/hapus <code>KODE</code> · hapus catatan

🎯 <b>Rencana</b>
/budget · batas belanja per kategori, diingatkan kalau hampir habis
/target · /nabung · /ambil · target tabungan
/rutin <code>netflix 54rb tgl 15</code> · tagihan, langganan, cicilan
/bolehbeli <code>sepatu 800rb</code> · cek aman nggak belinya

👨‍👩‍👧 <b>Bareng keluarga</b>
/grup · pindah grup (pribadi atau keluarga)
<code>#keluarga</code> di akhir pesan · catat ke grup itu sekali saja
/patungan <code>makan 300rb andi budi</code> · bagi tagihan
/hutang · /piutang · /bayar · catat hutang-piutang
/transfer <code>500rb dari bca ke gopay</code> · pindah saldo antar kantong

🔥 <b>Biar semangat</b>
/xp · level, XP, dan runtutan mencatat
/tantangan · tantangan hemat minggu ini

⚙️ <b>Pengaturan</b>
/gajian <code>25</code> · tanggal mulai periode bulanan
/pengingat · pengingat harian dan ringkasan Senin
/bahasa · Indonesia / English
/dashboard · buka dashboard di web";

const HELP_EN: &str = "✦ <b>kemanaduit.id</b> · your money-tracking assistant

📝 <b>Recording</b>
Just send a name and an amount:
• <code>coffee 18k</code>
• <code>lunch 25k with gopay</code> · pick a wallet
• <code>coffee 18k, parking 5k</code> · several at once
• <code>+5m salary</code> · a + means income
• 📷 a photo of a receipt or transfer proof · read automatically
Every entry gets a <b>Code</b> (shown in the bot's reply) to edit or delete it.

📊 <b>Summaries</b>
/today · /week · /month · income, spending, top categories
/balance · balance of each wallet
/insight · where your money went this period; add <code>last</code> for the previous one

✏️ <b>Change entries</b>
/undo · undo the last entry
/edit <code>CODE 30k</code> · change the amount
/edit <code>CODE iced latte</code> · change the note
/delete <code>CODE</code> · delete an entry

🎯 <b>Plans</b>
/budget · spending limits per category, with a heads-up near the limit
/goal · /save · /withdraw · savings goals
/recurring <code>netflix 54k day 15</code> · bills, subscriptions, installments
/canibuy <code>shoes 800k</code> · check whether you can afford it

👨‍👩‍👧 <b>With family</b>
/group · switch group (personal or family)
<code>#family</code> at the end of a message · record into that group just once
/split <code>dinner 300k andi budi</code> · split a bill
/owe · /lent · /paid · track debts
/transfer <code>500k from bca to gopay</code> · move money between wallets

🔥 <b>Stay motivated</b>
/xp · level, XP and recording streak
/challenge · this week's savings challenge

⚙️ <b>Settings</b>
/payday <code>25</code> · the day your monthly period starts
/reminder · daily reminder and Monday summary
/language · English / Indonesia
/dashboard · open the dashboard on the web";

/// Usage for `/edit` or `/hapus` sent without a code (e.g. tapped in /help).
pub fn code_command_usage(text: &str, lang: Lang) -> Option<&'static str> {
    let head = text.split_whitespace().next()?.trim_start_matches('/');
    let name = head.split('@').next()?.to_lowercase();
    match (name.as_str(), lang) {
        ("edit", Lang::Id) => Some(
            "Format: /edit KODE NOMINAL atau /edit KODE CATATAN\n\
             Contoh: /edit K7P2X 30rb\n\
             Kode ada di balasan bot saat mencatat. Untuk yang terakhir, cukup /undo lalu catat ulang.",
        ),
        ("edit", Lang::En) => Some(
            "Format: /edit CODE AMOUNT or /edit CODE NOTE\n\
             Example: /edit K7P2X 30k\n\
             The code is in the bot's reply when you record. For the last entry, /undo and record again.",
        ),
        ("hapus" | "delete", Lang::Id) => Some(
            "Format: /hapus KODE\nContoh: /hapus K7P2X\n\
             Kode ada di balasan bot saat mencatat. Untuk yang terakhir, cukup /undo.",
        ),
        ("hapus" | "delete", Lang::En) => Some(
            "Format: /delete CODE\nExample: /delete K7P2X\n\
             The code is in the bot's reply when you record. For the last entry, just /undo.",
        ),
        _ => None,
    }
}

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

/// After `/start link_…` connected this Telegram account to a web account.
pub fn telegram_linked(lang: Lang, name: &str, moved: bool) -> String {
    match (lang, moved) {
        (Lang::Id, false) => format!(
            "✅ Telegram terhubung ke akun {name}.\nSekarang catat transaksi lewat chat, misalnya: makan siang 25rb."
        ),
        (Lang::Id, true) => format!(
            "✅ Telegram terhubung. Akun web yang masih kosong digabung ke akun {name} milikmu, \
             jadi silakan masuk lagi di web (Google atau tombol di bawah)."
        ),
        (Lang::En, false) => format!(
            "✅ Telegram is connected to {name}'s account.\nRecord by chat now, e.g. lunch 25k."
        ),
        (Lang::En, true) => format!(
            "✅ Telegram connected. The empty web account was merged into your account {name}, \
             so sign in again on the web (Google or the button below)."
        ),
    }
}

/// The `/start link_…` code was unknown, used or expired.
pub fn telegram_link_expired(lang: Lang) -> &'static str {
    match lang {
        Lang::Id => "Link penghubung sudah kedaluwarsa atau sudah dipakai. Buat yang baru dari Pengaturan di web.",
        Lang::En => "That connect link has expired or was already used. Make a new one from Settings on the web.",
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

fn on_off(lang: Lang, on: bool) -> &'static str {
    match (lang, on) {
        (Lang::Id, true) => "nyala",
        (Lang::Id, false) => "mati",
        (Lang::En, true) => "on",
        (Lang::En, false) => "off",
    }
}

/// `/pengingat` status (also the reply after changing it).
pub fn reminder_status(lang: Lang, enabled: bool, hour: i16, weekly: bool) -> String {
    let daily = if enabled {
        format!("{} ({hour:02}:00)", on_off(lang, true))
    } else {
        on_off(lang, false).to_string()
    };
    let weekly = on_off(lang, weekly);
    match lang {
        Lang::Id => format!(
            "⏰ Pengingat\n\
Harian: {daily}\n\
Ringkasan mingguan (Senin pagi): {weekly}\n\
\n\
Pengingat harian hanya dikirim kalau hari itu belum ada catatan.\n\
\n\
Ubah:\n\
/pengingat 21: ganti jam\n\
/pengingat off atau on\n\
/pengingat mingguan off atau on"
        ),
        Lang::En => format!(
            "⏰ Reminders\n\
Daily: {daily}\n\
Weekly summary (Monday morning): {weekly}\n\
\n\
The daily reminder is only sent when nothing was recorded that day.\n\
\n\
Change it:\n\
/reminder 21: change the hour\n\
/reminder off or on\n\
/reminder weekly off or on"
        ),
    }
}

/// Title of the budget list.
pub fn budgets_title(lang: Lang, group: &str, range: &str) -> String {
    match lang {
        Lang::Id => format!("🎯 Budget ({group})\n{range}"),
        Lang::En => format!("🎯 Budgets ({group})\n{range}"),
    }
}

/// One budget line: `🍜 Makan: Rp1.200.000 / Rp2.000.000 (60%)`, plus what is left.
pub fn budget_line(
    lang: Lang,
    icon: &str,
    name: &str,
    spent: &str,
    budget: &str,
    pct: i64,
    left: Option<&str>,
) -> String {
    let mark = if pct >= 100 {
        "🔴"
    } else if pct >= 80 {
        "🟠"
    } else {
        "🟢"
    };
    let tail = match (lang, left) {
        (Lang::Id, Some(l)) => format!("sisa {l}"),
        (Lang::En, Some(l)) => format!("{l} left"),
        (Lang::Id, None) => "lewat budget".to_string(),
        (Lang::En, None) => "over budget".to_string(),
    };
    format!("{mark} {icon} {name}\n   {spent} / {budget} ({pct}%), {tail}")
}

pub fn budget_set(lang: Lang, name: &str, amount: &str) -> String {
    match lang {
        Lang::Id => format!("✅ Budget {name} diatur ke {amount} per bulan."),
        Lang::En => format!("✅ {name} budget set to {amount} a month."),
    }
}

pub fn budget_cleared(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Id => format!("✅ Budget {name} dihapus."),
        Lang::En => format!("✅ {name} budget removed."),
    }
}

pub fn budget_category_not_found(lang: Lang, name: &str) -> String {
    match lang {
        Lang::Id => {
            format!("Kategori \"{name}\" tidak ditemukan. Cek nama kategorinya di dashboard.")
        }
        Lang::En => {
            format!("Category \"{name}\" not found. Check the category name in the dashboard.")
        }
    }
}

/// Alert appended after a transaction pushes a category over a threshold.
pub fn budget_alert(
    lang: Lang,
    icon: &str,
    name: &str,
    threshold: i16,
    spent: &str,
    budget: &str,
) -> String {
    match (lang, threshold >= 100) {
        (Lang::Id, true) => format!("🔴 Budget {icon} {name} sudah habis: {spent} dari {budget}."),
        (Lang::Id, false) => {
            format!("🟠 Budget {icon} {name} sudah terpakai {threshold}%: {spent} dari {budget}.")
        }
        (Lang::En, true) => {
            format!("🔴 Your {icon} {name} budget is used up: {spent} of {budget}.")
        }
        (Lang::En, false) => {
            format!("🟠 {threshold}% of your {icon} {name} budget is used: {spent} of {budget}.")
        }
    }
}

pub fn weekly_title(lang: Lang, range: &str) -> String {
    match lang {
        Lang::Id => format!("📅 Ringkasan minggu lalu\n{range}"),
        Lang::En => format!("📅 Last week's summary\n{range}"),
    }
}

/// Expense change vs the week before, in percent (positive = spent more).
pub fn weekly_change(lang: Lang, pct: i64) -> String {
    match (lang, pct.signum()) {
        (Lang::Id, 1) => format!("📈 Pengeluaran naik {pct}% dari minggu sebelumnya."),
        (Lang::Id, -1) => format!(
            "📉 Pengeluaran turun {}% dari minggu sebelumnya. Mantap!",
            -pct
        ),
        (Lang::Id, _) => "Pengeluaran sama dengan minggu sebelumnya.".to_string(),
        (Lang::En, 1) => format!("📈 Spending is up {pct}% from the week before."),
        (Lang::En, -1) => format!("📉 Spending is down {}% from the week before. Nice!", -pct),
        (Lang::En, _) => "Spending is the same as the week before.".to_string(),
    }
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

    /// Help goes out as Telegram HTML: only <b>/<code> tags, balanced, and no
    /// bare `&`, `<` or `>` (Telegram rejects the whole message otherwise).
    #[test]
    fn help_is_valid_telegram_html() {
        for lang in [Lang::Id, Lang::En] {
            let help = Text::Help.get(lang);
            let mut rest = help;
            let mut open: Vec<&str> = Vec::new();
            while let Some(i) = rest.find('<') {
                let end = rest[i..].find('>').expect("unclosed tag") + i;
                let tag = &rest[i + 1..end];
                match tag.strip_prefix('/') {
                    Some(name) => assert_eq!(open.pop(), Some(name), "{tag}"),
                    None => {
                        assert!(["b", "code"].contains(&tag), "{tag}");
                        open.push(tag);
                    }
                }
                assert!(!rest[..i].contains('>'), "bare > in {lang:?}");
                rest = &rest[end + 1..];
            }
            assert!(open.is_empty() && !rest.contains('>'));
            assert!(!help.contains('&'), "bare & in {lang:?}");
        }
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
