//! Spreadsheet export of transactions. The workbook itself is built by the
//! pure [`xlsx::build_workbook`]; this module holds the summary maths and the
//! human-readable (Indonesian) labels shared by the API layer and the workbook.

use std::collections::HashMap;

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use chrono_tz::Tz;

use crate::domain::{transactions::TxView, types::TxKind};

pub mod xlsx;

/// Largest number of rows written to one export (newest first).
pub const MAX_ROWS: usize = 10_000;

pub const CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

pub const NO_CATEGORY: &str = "Tanpa kategori";

const MONTHS: [&str; 12] = [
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
];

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
    pub fn from_rows(txs: &[TxView]) -> ExportSummary {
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
                    .map_or_else(|| NO_CATEGORY.to_string(), |c| c.name.clone());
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

pub fn kind_label(k: TxKind) -> &'static str {
    match k {
        TxKind::Income => "Pemasukan",
        TxKind::Expense => "Pengeluaran",
    }
}

/// e.g. "Jenis: Pengeluaran; Kategori: Makanan & Minuman; Cari: kopi", or "Tidak ada".
pub fn describe_filters(f: &ActiveFilters) -> String {
    let mut parts = Vec::new();
    if let Some(k) = f.kind {
        parts.push(format!("Jenis: {}", kind_label(k)));
    }
    if let Some(c) = &f.category {
        parts.push(format!("Kategori: {c}"));
    }
    if let Some(w) = &f.wallet {
        parts.push(format!("Kantong: {w}"));
    }
    if let Some(u) = &f.created_by {
        parts.push(format!("Dicatat oleh: {u}"));
    }
    if let Some(q) = f.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        parts.push(format!("Cari: {q}"));
    }
    if parts.is_empty() {
        "Tidak ada".to_string()
    } else {
        parts.join("; ")
    }
}

/// "1 Desember 2026".
pub fn date_words(d: NaiveDate) -> String {
    format!("{} {} {}", d.day(), MONTHS[d.month0() as usize], d.year())
}

/// "1 Desember 2026 – 31 Desember 2026", "Sejak …", "Sampai …" or "Semua waktu".
pub fn period_label(from: Option<NaiveDate>, to: Option<NaiveDate>) -> String {
    match (from, to) {
        (Some(f), Some(t)) => format!("{} – {}", date_words(f), date_words(t)),
        (Some(f), None) => format!("Sejak {}", date_words(f)),
        (None, Some(t)) => format!("Sampai {}", date_words(t)),
        (None, None) => "Semua waktu".to_string(),
    }
}

/// "24 Desember 2026 14:05 (Asia/Jakarta)"; invalid tz falls back to Asia/Jakarta.
pub fn timestamp_label(at: DateTime<Utc>, tz: &str) -> String {
    let tz: Tz = tz.parse().unwrap_or(chrono_tz::Asia::Jakarta);
    let local = at.with_timezone(&tz);
    format!(
        "{} {:02}:{:02} ({})",
        date_words(local.date_naive()),
        local.hour(),
        local.minute(),
        tz.name()
    )
}

/// Never contains the group name (privacy): only the date range.
pub fn filename(from: Option<NaiveDate>, to: Option<NaiveDate>) -> String {
    match (from, to) {
        (None, None) => "northstar-transaksi-semua.xlsx".to_string(),
        (f, t) => format!(
            "northstar-transaksi-{}_{}.xlsx",
            f.map_or_else(|| "awal".to_string(), |d| d.to_string()),
            t.map_or_else(|| "akhir".to_string(), |d| d.to_string()),
        ),
    }
}

/// "10.000" (Indonesian thousands separator).
pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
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
            period_label(Some(d(2026, 12, 1)), Some(d(2026, 12, 31))),
            "1 Desember 2026 – 31 Desember 2026"
        );
        assert_eq!(period_label(None, None), "Semua waktu");
        assert_eq!(
            period_label(Some(d(2026, 1, 5)), None),
            "Sejak 5 Januari 2026"
        );
        assert_eq!(describe_filters(&ActiveFilters::default()), "Tidak ada");
        assert_eq!(
            describe_filters(&ActiveFilters {
                kind: Some(TxKind::Expense),
                category: Some("Makanan & Minuman".into()),
                q: Some(" kopi ".into()),
                ..Default::default()
            }),
            "Jenis: Pengeluaran; Kategori: Makanan & Minuman; Cari: kopi"
        );
        assert_eq!(thousands(10_000), "10.000");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_234_567), "1.234.567");
    }

    #[test]
    fn filenames_and_timestamp() {
        assert_eq!(filename(None, None), "northstar-transaksi-semua.xlsx");
        assert_eq!(
            filename(Some(d(2026, 12, 1)), Some(d(2026, 12, 31))),
            "northstar-transaksi-2026-12-01_2026-12-31.xlsx"
        );
        assert_eq!(
            filename(None, Some(d(2026, 12, 31))),
            "northstar-transaksi-awal_2026-12-31.xlsx"
        );
        let at = DateTime::parse_from_rfc3339("2026-12-24T07:05:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert_eq!(
            timestamp_label(at, "Asia/Jakarta"),
            "24 Desember 2026 14:05 (Asia/Jakarta)"
        );
        assert_eq!(
            timestamp_label(at, "bogus"),
            "24 Desember 2026 14:05 (Asia/Jakarta)"
        );
    }
}
