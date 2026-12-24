//! Spreadsheet export of transactions. The workbook itself is built by the
//! pure [`xlsx::build_workbook`]; this module holds the summary maths and the
//! human-readable labels (Indonesian or English, see [`Labels`]) shared by the
//! API layer and the workbook.

use std::collections::HashMap;

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use chrono_tz::Tz;

use crate::{
    domain::{transactions::TxView, types::TxKind},
    i18n::Lang,
};

pub mod xlsx;

/// Largest number of rows written to one export (newest first).
pub const MAX_ROWS: usize = 10_000;

pub const CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// Every fixed text in the export, per language.
pub struct Labels {
    pub sheet_transactions: &'static str,
    pub sheet_summary: &'static str,
    pub sheet_transfers: &'static str,
    pub col_from: &'static str,
    pub col_to: &'static str,
    pub col_fee: &'static str,
    pub col_date: &'static str,
    pub col_kind: &'static str,
    pub col_category: &'static str,
    pub col_note: &'static str,
    pub col_wallet: &'static str,
    pub col_recorded_by: &'static str,
    pub col_income: &'static str,
    pub col_expense: &'static str,
    pub col_code: &'static str,
    pub total: &'static str,
    pub income: &'static str,
    pub expense: &'static str,
    pub no_category: &'static str,
    pub summary_title: &'static str,
    pub period: &'static str,
    pub active_filters: &'static str,
    pub generated: &'static str,
    pub total_income: &'static str,
    pub total_expense: &'static str,
    pub net: &'static str,
    pub tx_count: &'static str,
    pub expense_by_category: &'static str,
    pub income_by_category: &'static str,
    pub amount: &'static str,
    pub share: &'static str,
    pub no_data: &'static str,
    pub filter_kind: &'static str,
    pub filter_search: &'static str,
    pub no_filters: &'static str,
    pub unknown: &'static str,
    pub since: &'static str,
    pub until: &'static str,
    pub all_time: &'static str,
    pub file_prefix: &'static str,
    pub file_all: &'static str,
    pub file_start: &'static str,
    pub file_end: &'static str,
    pub thousands_sep: char,
    months: [&'static str; 12],
}

const ID: Labels = Labels {
    sheet_transactions: "Transaksi",
    sheet_summary: "Ringkasan",
    sheet_transfers: "Transfer",
    col_from: "Dari",
    col_to: "Ke",
    col_fee: "Biaya admin",
    col_date: "Tanggal",
    col_kind: "Jenis",
    col_category: "Kategori",
    col_note: "Catatan",
    col_wallet: "Kantong",
    col_recorded_by: "Dicatat oleh",
    col_income: "Pemasukan",
    col_expense: "Pengeluaran",
    col_code: "Kode",
    total: "Total",
    income: "Pemasukan",
    expense: "Pengeluaran",
    no_category: "Tanpa kategori",
    summary_title: "Ringkasan kemanaduit.id",
    period: "Periode",
    active_filters: "Filter aktif",
    generated: "Dibuat",
    total_income: "Total Pemasukan",
    total_expense: "Total Pengeluaran",
    net: "Selisih",
    tx_count: "Jumlah transaksi",
    expense_by_category: "Pengeluaran per Kategori",
    income_by_category: "Pemasukan per Kategori",
    amount: "Jumlah",
    share: "Persen",
    no_data: "Tidak ada data",
    filter_kind: "Jenis",
    filter_search: "Cari",
    no_filters: "Tidak ada",
    unknown: "(tidak dikenal)",
    since: "Sejak",
    until: "Sampai",
    all_time: "Semua waktu",
    file_prefix: "kemanaduit-transaksi",
    file_all: "semua",
    file_start: "awal",
    file_end: "akhir",
    thousands_sep: '.',
    months: [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ],
};

const EN: Labels = Labels {
    sheet_transactions: "Transactions",
    sheet_summary: "Summary",
    sheet_transfers: "Transfers",
    col_from: "From",
    col_to: "To",
    col_fee: "Fee",
    col_date: "Date",
    col_kind: "Type",
    col_category: "Category",
    col_note: "Note",
    col_wallet: "Wallet",
    col_recorded_by: "Recorded by",
    col_income: "Income",
    col_expense: "Expense",
    col_code: "Code",
    total: "Total",
    income: "Income",
    expense: "Expense",
    no_category: "Uncategorized",
    summary_title: "kemanaduit.id Summary",
    period: "Period",
    active_filters: "Active filters",
    generated: "Generated",
    total_income: "Total Income",
    total_expense: "Total Expenses",
    net: "Net",
    tx_count: "Number of transactions",
    expense_by_category: "Expenses by Category",
    income_by_category: "Income by Category",
    amount: "Amount",
    share: "Share",
    no_data: "No data",
    filter_kind: "Type",
    filter_search: "Search",
    no_filters: "None",
    unknown: "(unknown)",
    since: "Since",
    until: "Until",
    all_time: "All time",
    file_prefix: "kemanaduit-transactions",
    file_all: "all",
    file_start: "start",
    file_end: "end",
    thousands_sep: ',',
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
};

pub fn labels(lang: Lang) -> &'static Labels {
    match lang {
        Lang::Id => &ID,
        Lang::En => &EN,
    }
}

/// Everything about the export that is not a transaction row.
#[derive(Debug, Clone)]
pub struct ExportOptions {
    /// Shared group: adds the "Dicatat oleh" column.
    pub shared: bool,
    /// More rows matched than [`MAX_ROWS`]; adds a note on the summary sheet.
    pub truncated: bool,
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    /// Output of [`describe_filters`].
    pub filters: String,
    pub generated_at: DateTime<Utc>,
    /// IANA timezone of the requesting user.
    pub timezone: String,
    /// Language of the requesting user (labels, sheet names).
    pub lang: Lang,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CategoryTotal {
    pub name: String,
    pub amount: i64,
    /// Fraction of the kind's total (0.0..=1.0).
    pub share: f64,
}

/// Totals computed from exactly the exported rows, so the summary sheet
/// always agrees with the transaction sheet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExportSummary {
    pub income: i64,
    pub expense: i64,
    pub count: usize,
    pub expense_by_category: Vec<CategoryTotal>,
    pub income_by_category: Vec<CategoryTotal>,
}

impl ExportSummary {
    /// `lang` names the uncategorised bucket.
    pub fn from_rows(txs: &[TxView], lang: Lang) -> ExportSummary {
        let mut s = ExportSummary {
            count: txs.len(),
            ..Default::default()
        };
        // Keyed by category id (None = uncategorised); first-seen name wins.
        let mut by_cat: [HashMap<Option<i64>, (String, i64)>; 2] = Default::default();
        for t in txs {
            let idx = match t.kind {
                TxKind::Expense => {
                    s.expense += t.amount;
                    0
                }
                TxKind::Income => {
                    s.income += t.amount;
                    1
                }
            };
            let key = t.category.as_ref().map(|c| c.id);
            let entry = by_cat[idx].entry(key).or_insert_with(|| {
                let name = t
                    .category
                    .as_ref()
                    .map_or_else(|| labels(lang).no_category.to_string(), |c| c.name.clone());
                (name, 0)
            });
            entry.1 += t.amount;
        }
        let [exp, inc] = by_cat;
        s.expense_by_category = ranked(exp, s.expense);
        s.income_by_category = ranked(inc, s.income);
        s
    }
}

fn ranked(map: HashMap<Option<i64>, (String, i64)>, total: i64) -> Vec<CategoryTotal> {
    let mut v: Vec<CategoryTotal> = map
        .into_values()
        .map(|(name, amount)| CategoryTotal {
            name,
            amount,
            share: if total > 0 {
                amount as f64 / total as f64
            } else {
                0.0
            },
        })
        .collect();
    v.sort_by(|a, b| b.amount.cmp(&a.amount).then_with(|| a.name.cmp(&b.name)));
    v
}

/// Human labels of the active filters (names already resolved by the caller).
#[derive(Debug, Clone, Default)]
pub struct ActiveFilters {
    pub kind: Option<TxKind>,
    pub category: Option<String>,
    pub wallet: Option<String>,
    pub created_by: Option<String>,
    pub q: Option<String>,
}

pub fn kind_label(lang: Lang, k: TxKind) -> &'static str {
    let l = labels(lang);
    match k {
        TxKind::Income => l.income,
        TxKind::Expense => l.expense,
    }
}

/// e.g. "Jenis: Pengeluaran; Kategori: Makanan & Minuman; Cari: kopi", or "Tidak ada".
pub fn describe_filters(lang: Lang, f: &ActiveFilters) -> String {
    let l = labels(lang);
    let mut parts = Vec::new();
    if let Some(k) = f.kind {
        parts.push(format!("{}: {}", l.filter_kind, kind_label(lang, k)));
    }
    if let Some(c) = &f.category {
        parts.push(format!("{}: {c}", l.col_category));
    }
    if let Some(w) = &f.wallet {
        parts.push(format!("{}: {w}", l.col_wallet));
    }
    if let Some(u) = &f.created_by {
        parts.push(format!("{}: {u}", l.col_recorded_by));
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        parts.push(format!("{}: {q}", l.filter_search));
    }
    if parts.is_empty() {
        l.no_filters.to_string()
    } else {
        parts.join("; ")
    }
}

/// "1 Desember 2026" / "1 December 2026".
pub fn date_words(lang: Lang, d: NaiveDate) -> String {
    let month = labels(lang).months[d.month0() as usize];
    format!("{} {month} {}", d.day(), d.year())
}

/// "1 Desember 2026 – 31 Desember 2026", "Sejak …", "Sampai …" or "Semua waktu".
pub fn period_label(lang: Lang, from: Option<NaiveDate>, to: Option<NaiveDate>) -> String {
    let l = labels(lang);
    match (from, to) {
        (Some(f), Some(t)) => format!("{} – {}", date_words(lang, f), date_words(lang, t)),
        (Some(f), None) => format!("{} {}", l.since, date_words(lang, f)),
        (None, Some(t)) => format!("{} {}", l.until, date_words(lang, t)),
        (None, None) => l.all_time.to_string(),
    }
}

/// "24 Desember 2026 14:05 (Asia/Jakarta)"; invalid tz falls back to Asia/Jakarta.
pub fn timestamp_label(lang: Lang, at: DateTime<Utc>, tz: &str) -> String {
    let tz: Tz = tz.parse().unwrap_or(chrono_tz::Asia::Jakarta);
    let local = at.with_timezone(&tz);
    format!(
        "{} {:02}:{:02} ({})",
        date_words(lang, local.date_naive()),
        local.hour(),
        local.minute(),
        tz.name()
    )
}

/// Never contains the group name (privacy): only the date range.
pub fn filename(lang: Lang, from: Option<NaiveDate>, to: Option<NaiveDate>) -> String {
    let l = labels(lang);
    let prefix = l.file_prefix;
    match (from, to) {
        (None, None) => format!("{prefix}-{}.xlsx", l.file_all),
        (f, t) => format!(
            "{prefix}-{}_{}.xlsx",
            f.map_or_else(|| l.file_start.to_string(), |d| d.to_string()),
            t.map_or_else(|| l.file_end.to_string(), |d| d.to_string()),
        ),
    }
}

/// "10.000" (Indonesian) / "10,000" (English).
pub fn thousands(lang: Lang, n: usize) -> String {
    let sep = labels(lang).thousands_sep;
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn labels() {
        assert_eq!(
            period_label(Lang::Id, Some(d(2026, 12, 1)), Some(d(2026, 12, 31))),
            "1 Desember 2026 – 31 Desember 2026"
        );
        assert_eq!(period_label(Lang::Id, None, None), "Semua waktu");
        assert_eq!(
            period_label(Lang::Id, Some(d(2026, 1, 5)), None),
            "Sejak 5 Januari 2026"
        );
        assert_eq!(
            describe_filters(Lang::Id, &ActiveFilters::default()),
            "Tidak ada"
        );
        assert_eq!(
            describe_filters(
                Lang::Id,
                &ActiveFilters {
                    kind: Some(TxKind::Expense),
                    category: Some("Makanan & Minuman".into()),
                    q: Some(" kopi ".into()),
                    ..Default::default()
                }
            ),
            "Jenis: Pengeluaran; Kategori: Makanan & Minuman; Cari: kopi"
        );
        assert_eq!(thousands(Lang::Id, 10_000), "10.000");
        assert_eq!(thousands(Lang::Id, 999), "999");
        assert_eq!(thousands(Lang::Id, 1_234_567), "1.234.567");
    }

    #[test]
    fn filenames_and_timestamp() {
        assert_eq!(
            filename(Lang::Id, None, None),
            "kemanaduit-transaksi-semua.xlsx"
        );
        assert_eq!(
            filename(Lang::Id, Some(d(2026, 12, 1)), Some(d(2026, 12, 31))),
            "kemanaduit-transaksi-2026-12-01_2026-12-31.xlsx"
        );
        assert_eq!(
            filename(Lang::Id, None, Some(d(2026, 12, 31))),
            "kemanaduit-transaksi-awal_2026-12-31.xlsx"
        );
        let at = DateTime::parse_from_rfc3339("2026-12-24T07:05:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert_eq!(
            timestamp_label(Lang::Id, at, "Asia/Jakarta"),
            "24 Desember 2026 14:05 (Asia/Jakarta)"
        );
        assert_eq!(
            timestamp_label(Lang::Id, at, "bogus"),
            "24 Desember 2026 14:05 (Asia/Jakarta)"
        );
    }

    #[test]
    fn english_labels() {
        let en = Lang::En;
        assert_eq!(
            period_label(en, Some(d(2026, 12, 1)), Some(d(2026, 12, 31))),
            "1 December 2026 – 31 December 2026"
        );
        assert_eq!(period_label(en, None, None), "All time");
        assert_eq!(
            period_label(en, None, Some(d(2026, 5, 2))),
            "Until 2 May 2026"
        );
        assert_eq!(describe_filters(en, &ActiveFilters::default()), "None");
        assert_eq!(
            describe_filters(
                en,
                &ActiveFilters {
                    kind: Some(TxKind::Income),
                    wallet: Some("Cash".into()),
                    created_by: Some("Rina".into()),
                    q: Some("salary".into()),
                    ..Default::default()
                }
            ),
            "Type: Income; Wallet: Cash; Recorded by: Rina; Search: salary"
        );
        assert_eq!(thousands(en, 10_000), "10,000");
        assert_eq!(filename(en, None, None), "kemanaduit-transactions-all.xlsx");
        assert_eq!(
            filename(en, Some(d(2026, 12, 1)), None),
            "kemanaduit-transactions-2026-12-01_end.xlsx"
        );
    }
}
