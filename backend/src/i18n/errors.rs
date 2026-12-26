use super::Lang;

/// A user-facing error message. Rendered in the requester's language by
/// [`Msg::render`]; the API layer picks the language per request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    // Generic
    NotFound,
    Forbidden,
    Unauthorized,
    UnsupportedMediaType,
    Internal,
    InvalidBody,
    InvalidParams,
    // Users / auth
    NameRequired,
    DisplayNameLength,
    UnknownTimezone,
    PeriodStartDay,
    UnknownLanguage,
    ReminderHour,
    // Groups / invites
    GroupNameLength,
    OwnerCannotLeave,
    PersonalGroupUndeletable,
    PersonalGroupNoInvites,
    InviteLabelTooLong,
    InviteNoLongerValid,
    AlreadyMember,
    // Wallets
    WalletNameRequired,
    WalletNameTooLong,
    InitialBalanceTooLarge,
    AliasTooLong,
    WalletNameTaken,
    DefaultWalletBusy,
    DefaultWalletUndeletable,
    // Categories
    KeywordTooLong,
    CategoryNameRequired,
    CategoryNameTooLong,
    BudgetAmount,
    // Goals / debts
    GoalNameLength,
    GoalNameTaken,
    GoalTarget,
    EntryAmount,
    WithdrawTooMuch,
    GoalWalletMode,
    GoalWalletDefault,
    GoalWalletTaken,
    GoalWalletIsSavings,
    GoalSameWallet,
    WalletUsedBySavings,
    RecurringNote,
    ImportTooMany,
    SplitPeople,
    SplitAmounts,
    ImportFile,
    ImportFailed,
    RecurringRemind,
    RecurringInstallments,
    ChallengeAlreadyPicked,
    ChallengeInvalid,
    GoogleAlreadyLinked,
    GoogleTaken,
    TelegramAlreadyLinked,
    TelegramTaken,
    GoogleOff,
    TelegramOff,
    PushOff,
    PushInvalid,
    LoginFailed,
    PersonLength,
    DebtAmount,
    PaymentTooMuch,
    // Receipts
    ReceiptOff,
    ReceiptImage,
    ReceiptLimit,
    ReceiptFailed,
    BudgetIncomeCategory,
    ColorFormat,
    IconTooLong,
    CategoryNameTaken,
    TooManyKeywords { max: usize },
    KeywordInUse { keyword: String, category: String },
    CategoryKindLocked,
    // Transactions / reports
    AmountNotPositive,
    AmountTooLarge,
    NoteTooLong,
    InvalidCategory,
    InvalidWallet,
    TransferSameWallet,
    InvalidCursor,
    InvalidDateRange,
    FromAfterTo,
}

impl Msg {
    pub fn render(&self, lang: Lang) -> String {
        if let Some(s) = self.fixed(lang) {
            return s.to_string();
        }
        match (self, lang) {
            (Msg::TooManyKeywords { max }, Lang::Id) => {
                format!("Maksimal {max} keyword per kategori.")
            }
            (Msg::TooManyKeywords { max }, Lang::En) => {
                format!("A category can have at most {max} keywords.")
            }
            (Msg::KeywordInUse { keyword, category }, Lang::Id) => {
                format!("Keyword \"{keyword}\" sudah digunakan di kategori \"{category}\".")
            }
            (Msg::KeywordInUse { keyword, category }, Lang::En) => {
                format!("The keyword \"{keyword}\" is already used by the \"{category}\" category.")
            }
            _ => String::new(),
        }
    }

    fn fixed(&self, lang: Lang) -> Option<&'static str> {
        let (id, en) = match self {
            Msg::NotFound => ("Data tidak ditemukan.", "Not found."),
            Msg::Forbidden => (
                "Kamu tidak punya izin untuk melakukan ini.",
                "You don't have permission to do this.",
            ),
            Msg::Unauthorized => ("Silakan masuk terlebih dahulu.", "Please sign in first."),
            Msg::UnsupportedMediaType => (
                "Content-Type harus application/json.",
                "Content-Type must be application/json.",
            ),
            Msg::Internal => (
                "Terjadi kesalahan pada server.",
                "Something went wrong on the server.",
            ),
            Msg::InvalidBody => ("Isi permintaan tidak valid.", "Invalid request body."),
            Msg::InvalidParams => ("Parameter tidak valid.", "Invalid parameters."),
            Msg::NameRequired => ("Nama tidak boleh kosong.", "Name can't be empty."),
            Msg::DisplayNameLength => (
                "Nama harus 1 sampai 64 karakter.",
                "Name must be 1 to 64 characters.",
            ),
            Msg::UnknownTimezone => ("Zona waktu tidak dikenal.", "Unknown time zone."),
            Msg::PeriodStartDay => (
                "Tanggal awal periode harus 1–31.",
                "Period start day must be 1–31.",
            ),
            Msg::ReminderHour => ("Jam pengingat harus 0–23.", "Reminder hour must be 0–23."),
            Msg::UnknownLanguage => (
                "Bahasa tidak dikenal. Pilih \"id\" atau \"en\".",
                "Unknown language. Use \"id\" or \"en\".",
            ),
            Msg::GroupNameLength => (
                "Nama grup harus 1 sampai 100 karakter.",
                "Group name must be 1 to 100 characters.",
            ),
            Msg::OwnerCannotLeave => (
                "Owner tidak bisa keluar dari grupnya sendiri.",
                "The owner can't leave their own group.",
            ),
            Msg::PersonalGroupUndeletable => (
                "Grup Personal tidak bisa dihapus.",
                "Your Personal group can't be deleted.",
            ),
            Msg::PersonalGroupNoInvites => (
                "Grup Personal tidak bisa mengundang anggota.",
                "You can't invite members to a Personal group.",
            ),
            Msg::InviteLabelTooLong => (
                "Label undangan maksimal 100 karakter.",
                "Invite label can be at most 100 characters.",
            ),
            Msg::InviteNoLongerValid => (
                "Link undangan sudah tidak berlaku.",
                "This invite link is no longer valid.",
            ),
            Msg::AlreadyMember => (
                "Kamu sudah menjadi anggota grup ini.",
                "You're already a member of this group.",
            ),
            Msg::WalletNameRequired => ("Nama kantong wajib diisi.", "Wallet name is required."),
            Msg::WalletNameTooLong => (
                "Nama kantong maksimal 50 karakter.",
                "Wallet name can be at most 50 characters.",
            ),
            Msg::InitialBalanceTooLarge => (
                "Saldo awal terlalu besar.",
                "Starting balance is too large.",
            ),
            Msg::AliasTooLong => (
                "Alias maksimal 40 karakter.",
                "An alias can be at most 40 characters.",
            ),
            Msg::WalletNameTaken => (
                "Nama kantong sudah dipakai.",
                "That wallet name is already taken.",
            ),
            Msg::DefaultWalletBusy => (
                "Kantong utama sedang diubah, coba lagi.",
                "The main wallet is being changed, please try again.",
            ),
            Msg::DefaultWalletUndeletable => (
                "Kantong utama tidak bisa dihapus.",
                "The main wallet can't be deleted.",
            ),
            Msg::KeywordTooLong => (
                "Keyword maksimal 40 karakter.",
                "A keyword can be at most 40 characters.",
            ),
            Msg::CategoryNameRequired => {
                ("Nama kategori wajib diisi.", "Category name is required.")
            }
            Msg::CategoryNameTooLong => (
                "Nama kategori maksimal 50 karakter.",
                "Category name can be at most 50 characters.",
            ),
            Msg::GoalNameLength => (
                "Nama target harus 1 sampai 60 karakter.",
                "Goal name must be 1 to 60 characters.",
            ),
            Msg::GoalNameTaken => (
                "Nama target sudah dipakai.",
                "That goal name is already taken.",
            ),
            Msg::GoalTarget => (
                "Target harus lebih dari 0 dan paling besar Rp1 triliun.",
                "The target must be more than 0 and at most Rp1 trillion.",
            ),
            Msg::EntryAmount => (
                "Nominal tidak boleh 0 dan paling besar Rp1 triliun.",
                "The amount can't be 0 and must be at most Rp1 trillion.",
            ),
            Msg::GoalWalletMode => (
                "Pilih kantong dan cara menyimpannya.",
                "Pick a wallet and how the money is kept.",
            ),
            Msg::GoalWalletDefault => (
                "Kantong utama tidak bisa jadi kantong tabungan khusus. Pilih kantong lain atau sisihkan saja.",
                "The main wallet can't be a dedicated savings wallet. Pick another wallet or set the money aside.",
            ),
            Msg::GoalWalletTaken => (
                "Kantong ini sudah jadi kantong khusus target lain.",
                "This wallet is already the dedicated wallet of another goal.",
            ),
            Msg::GoalWalletIsSavings => (
                "Kantong ini kantong khusus target lain; pilih kantong biasa untuk disisihkan.",
                "This wallet belongs to another goal; pick an everyday wallet to set money aside in.",
            ),
            Msg::GoalSameWallet => (
                "Pilih kantong lain sebagai asal/tujuan, bukan kantong tabungannya sendiri.",
                "Pick another wallet to move money from or to, not the savings wallet itself.",
            ),
            Msg::SplitPeople => (
                "Tambahkan 1 sampai 20 orang untuk patungan.",
                "Add 1 to 20 people to split with.",
            ),
            Msg::SplitAmounts => (
                "Bagian per orang tidak cocok dengan totalnya. Cek lagi nominalnya.",
                "The shares don't add up to the total. Check the amounts.",
            ),
            Msg::ImportTooMany => (
                "Maksimal 1.000 baris sekali impor. Pecah filenya per bulan.",
                "At most 1,000 rows per import. Split the file by month.",
            ),
            Msg::ImportFile => (
                "Kirim PDF atau gambar mutasi (maks. 10 MB).",
                "Send a statement PDF or image (max 10 MB).",
            ),
            Msg::ImportFailed => (
                "Mutasi belum bisa dibaca. Coba lagi, atau pakai file CSV dari internet banking.",
                "Couldn't read the statement. Try again, or use a CSV from internet banking.",
            ),
            Msg::RecurringNote => (
                "Isi nama transaksi rutin (1–200 karakter), mis. Netflix.",
                "Name the recurring transaction (1–200 characters), e.g. Netflix.",
            ),
            Msg::RecurringRemind => (
                "Pengingat bisa 0 sampai 7 hari sebelumnya.",
                "The heads-up can be 0 to 7 days before.",
            ),
            Msg::RecurringInstallments => (
                "Jumlah cicilan 1–600 kali, dan yang sudah dibayar harus kurang dari itu.",
                "Installments must be 1–600, and those already paid fewer than that.",
            ),
            Msg::ChallengeAlreadyPicked => (
                "Tantangan minggu ini sudah dipilih. Pilihan baru muncul Senin depan.",
                "This week's challenge is already picked. New choices come next Monday.",
            ),
            Msg::ChallengeInvalid => (
                "Pilihan tantangan tidak ditemukan. Muat ulang lalu pilih lagi.",
                "That challenge isn't available. Reload and pick again.",
            ),
            Msg::GoogleAlreadyLinked => (
                "Akun ini sudah terhubung ke akun Google lain.",
                "This account is already connected to another Google account.",
            ),
            Msg::GoogleTaken => (
                "Akun Google itu sudah dipakai akun Kemanaduit lain yang berisi data.",
                "That Google account already belongs to another Kemanaduit account with data.",
            ),
            Msg::TelegramAlreadyLinked => (
                "Akun ini sudah terhubung ke akun Telegram lain.",
                "This account is already connected to another Telegram account.",
            ),
            Msg::TelegramTaken => (
                "Akun Telegram ini sudah dipakai akun Kemanaduit lain yang berisi data.",
                "This Telegram account already belongs to another Kemanaduit account with data.",
            ),
            Msg::GoogleOff => (
                "Login Google belum diaktifkan di server ini.",
                "Google sign-in isn't set up on this server.",
            ),
            Msg::PushOff => (
                "Notifikasi belum diaktifkan di server ini.",
                "Notifications aren't set up on this server.",
            ),
            Msg::PushInvalid => (
                "Data notifikasi dari browser tidak valid. Coba aktifkan lagi.",
                "The browser sent invalid notification data. Try turning it on again.",
            ),
            Msg::TelegramOff => (
                "Bot Telegram belum diatur di server ini.",
                "The Telegram bot isn't set up on this server.",
            ),
            Msg::LoginFailed => (
                "Login Google gagal. Coba lagi.",
                "Google sign-in failed. Try again.",
            ),
            Msg::WalletUsedBySavings => (
                "Kantong ini dipakai sebagai kantong tabungan target. Ubah targetnya dulu.",
                "This wallet holds a savings goal. Change the goal first.",
            ),
            Msg::WithdrawTooMuch => (
                "Penarikan melebihi jumlah yang sudah terkumpul.",
                "That's more than what has been saved.",
            ),
            Msg::PersonLength => (
                "Nama orang harus 1 sampai 60 karakter.",
                "The person's name must be 1 to 60 characters.",
            ),
            Msg::DebtAmount => (
                "Nominal harus lebih dari 0 dan paling besar Rp1 triliun.",
                "The amount must be more than 0 and at most Rp1 trillion.",
            ),
            Msg::PaymentTooMuch => (
                "Pembayaran melebihi sisa hutang.",
                "That payment is more than what's left.",
            ),
            Msg::ReceiptOff => (
                "Scan struk belum aktif di server ini.",
                "Receipt scanning isn't enabled on this server.",
            ),
            Msg::ReceiptImage => (
                "Gambar tidak valid. Pakai JPG, PNG, atau WebP maksimal 8 MB.",
                "Invalid image. Use a JPG, PNG or WebP up to 8 MB.",
            ),
            Msg::ReceiptLimit => (
                "Batas scan struk hari ini sudah tercapai (30 per hari).",
                "You've reached today's receipt scan limit (30 a day).",
            ),
            Msg::ReceiptFailed => (
                "Struk gagal dibaca. Coba lagi sebentar lagi.",
                "Couldn't read the receipt. Please try again in a moment.",
            ),
            Msg::BudgetAmount => (
                "Budget harus lebih dari 0 dan paling besar Rp1 triliun.",
                "Budget must be more than 0 and at most Rp1 trillion.",
            ),
            Msg::BudgetIncomeCategory => (
                "Budget hanya bisa untuk kategori pengeluaran.",
                "Budgets are only for expense categories.",
            ),
            Msg::ColorFormat => (
                "Warna harus berformat #RRGGBB.",
                "Color must be in #RRGGBB format.",
            ),
            Msg::IconTooLong => ("Ikon terlalu panjang.", "Icon is too long."),
            Msg::CategoryNameTaken => (
                "Nama kategori sudah dipakai.",
                "That category name is already taken.",
            ),
            Msg::CategoryKindLocked => (
                "Jenis kategori tidak bisa diubah karena sudah dipakai transaksi.",
                "The category type can't be changed because transactions already use it.",
            ),
            Msg::AmountNotPositive => (
                "Jumlah harus lebih dari 0.",
                "Amount must be greater than 0.",
            ),
            Msg::AmountTooLarge => (
                "Jumlah maksimal Rp1.000.000.000.000.",
                "Amount can be at most Rp1.000.000.000.000.",
            ),
            Msg::NoteTooLong => (
                "Catatan maksimal 200 karakter.",
                "Note can be at most 200 characters.",
            ),
            Msg::InvalidCategory => ("Kategori tidak valid.", "Invalid category."),
            Msg::InvalidWallet => ("Kantong tidak valid.", "Invalid wallet."),
            Msg::TransferSameWallet => (
                "Kantong asal dan tujuan harus berbeda.",
                "Pick two different wallets.",
            ),
            Msg::InvalidCursor => ("Cursor tidak valid.", "Invalid cursor."),
            Msg::InvalidDateRange => ("Rentang tanggal tidak valid.", "Invalid date range."),
            Msg::FromAfterTo => (
                "Tanggal awal tidak boleh setelah tanggal akhir.",
                "The start date can't be after the end date.",
            ),
            Msg::TooManyKeywords { .. } | Msg::KeywordInUse { .. } => return None,
        };
        Some(match lang {
            Lang::Id => id,
            Lang::En => en,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_both_languages() {
        assert_eq!(
            Msg::AmountNotPositive.render(Lang::Id),
            "Jumlah harus lebih dari 0."
        );
        assert_eq!(
            Msg::AmountNotPositive.render(Lang::En),
            "Amount must be greater than 0."
        );
        let m = Msg::KeywordInUse {
            keyword: "kopi".into(),
            category: "Makanan".into(),
        };
        assert_eq!(
            m.render(Lang::Id),
            "Keyword \"kopi\" sudah digunakan di kategori \"Makanan\"."
        );
        assert!(m.render(Lang::En).contains("\"Makanan\" category"));
        assert_eq!(
            Msg::TooManyKeywords { max: 30 }.render(Lang::Id),
            "Maksimal 30 keyword per kategori."
        );
    }
}
