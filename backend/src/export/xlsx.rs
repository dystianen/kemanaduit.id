//! Pure XLSX workbook builder: rows + summary in, file bytes out.
//!
//! Every user-provided text (notes, category/wallet names, member names, the
//! search term) goes through [`write_text`], which only ever uses
//! `write_string*` (never `write`/`write_formula`), so Excel stores it as a
//! literal string cell. Values that look like a formula additionally get the
//! quote-prefix cell style, so Excel keeps them literal even when the cell is
//! edited and confirmed.

use anyhow::Result;
use chrono::Datelike;
use rust_xlsxwriter::{
    column_number_to_name, ColNum, Color, ExcelDateTime, Format, FormatBorder, Formula, RowNum,
    Workbook, Worksheet,
};

use super::{
    kind_label, labels, period_label, thousands, timestamp_label, CategoryTotal, ExportOptions,
    ExportSummary, MAX_ROWS,
};
use crate::{
    domain::{transactions::TxView, transfers::Transfer, types::TxKind},
    i18n::Lang,
};

const MONEY: &str = "\"Rp\"#,##0;-\"Rp\"#,##0";
const HEADER_BG: u32 = 0x1E1E20;
const HEADER_FG: u32 = 0xF4F4F5;

struct Formats {
    header: Format,
    text: Format,
    text_guard: Format,
    date: Format,
    money: Format,
    count: Format,
    percent: Format,
    bold: Format,
    title: Format,
    note: Format,
    total_label: Format,
    total_money: Format,
    total_blank: Format,
}

impl Formats {
    fn new() -> Formats {
        let header = Format::new()
            .set_bold()
            .set_background_color(Color::RGB(HEADER_BG))
            .set_font_color(Color::RGB(HEADER_FG));
        let total = Format::new().set_bold().set_border_top(FormatBorder::Thin);
        Formats {
            header,
            text: Format::new(),
            text_guard: Format::new().set_quote_prefix(),
            date: Format::new().set_num_format("dd mmm yyyy"),
            money: Format::new().set_num_format(MONEY),
            count: Format::new().set_num_format("#,##0"),
            percent: Format::new().set_num_format("0.0%"),
            bold: Format::new().set_bold(),
            title: Format::new().set_bold().set_font_size(16),
            note: Format::new()
                .set_italic()
                .set_font_color(Color::RGB(0xB45309)),
            total_label: total.clone(),
            total_money: total.clone().set_num_format(MONEY),
            total_blank: total,
        }
    }
}

/// True when a spreadsheet app could read `s` as a formula / DDE payload.
pub fn looks_like_formula(s: &str) -> bool {
    s.starts_with(['=', '+', '-', '@', '\t', '\r'])
}

/// The only way user text reaches a cell: always a string cell.
fn write_text(ws: &mut Worksheet, row: RowNum, col: ColNum, s: &str, f: &Formats) -> Result<()> {
    let fmt = if looks_like_formula(s) {
        &f.text_guard
    } else {
        &f.text
    };
    ws.write_string_with_format(row, col, s, fmt)?;
    Ok(())
}

fn excel_date(d: chrono::NaiveDate) -> Result<ExcelDateTime> {
    Ok(ExcelDateTime::from_ymd(
        u16::try_from(d.year())?,
        d.month() as u8,
        d.day() as u8,
    )?)
}

/// `transfers` gets its own sheet, only when there are any.
pub fn build_workbook(
    txs: &[TxView],
    transfers: &[Transfer],
    summary: &ExportSummary,
    opts: &ExportOptions,
) -> Result<Vec<u8>> {
    let f = Formats::new();
    let l = labels(opts.lang);
    let mut wb = Workbook::new();

    let ws = wb.add_worksheet();
    ws.set_name(l.sheet_transactions)?;
    write_transactions(ws, txs, summary, opts, &f)?;

    let ws = wb.add_worksheet();
    ws.set_name(l.sheet_summary)?;
    write_summary(ws, summary, opts, &f)?;

    if !transfers.is_empty() {
        let ws = wb.add_worksheet();
        ws.set_name(l.sheet_transfers)?;
        write_transfers(ws, transfers, opts, &f)?;
    }

    Ok(wb.save_to_buffer()?)
}

fn write_transfers(
    ws: &mut Worksheet,
    transfers: &[Transfer],
    opts: &ExportOptions,
    f: &Formats,
) -> Result<()> {
    let l = labels(opts.lang);
    let mut headers: Vec<(&str, f64)> = vec![
        (l.col_date, 13.0),
        (l.col_from, 16.0),
        (l.col_to, 16.0),
        (l.amount, 16.0),
        (l.col_fee, 14.0),
        (l.col_note, 40.0),
    ];
    if opts.shared {
        headers.push((l.col_recorded_by, 18.0));
    }
    for (i, (name, width)) in headers.iter().enumerate() {
        let col = i as ColNum;
        ws.write_string_with_format(0, col, *name, &f.header)?;
        ws.set_column_width(col, *width)?;
    }
    for (i, t) in transfers.iter().enumerate() {
        let row = (i + 1) as RowNum;
        ws.write_datetime_with_format(row, 0, excel_date(t.occurred_on)?, &f.date)?;
        write_text(ws, row, 1, &t.from_wallet.name, f)?;
        write_text(ws, row, 2, &t.to_wallet.name, f)?;
        ws.write_number_with_format(row, 3, t.amount as f64, &f.money)?;
        ws.write_number_with_format(row, 4, t.fee as f64, &f.money)?;
        write_text(ws, row, 5, &t.note, f)?;
        if opts.shared {
            write_text(ws, row, 6, &t.created_by.display_name, f)?;
        }
    }
    ws.set_freeze_panes(1, 0)?;
    Ok(())
}

fn write_transactions(
    ws: &mut Worksheet,
    txs: &[TxView],
    summary: &ExportSummary,
    opts: &ExportOptions,
    f: &Formats,
) -> Result<()> {
    let l = labels(opts.lang);
    let mut headers: Vec<(&str, f64)> = vec![
        (l.col_date, 13.0),
        (l.col_kind, 13.0),
        (l.col_category, 22.0),
        (l.col_note, 40.0),
        (l.col_wallet, 16.0),
    ];
    if opts.shared {
        headers.push((l.col_recorded_by, 18.0));
    }
    headers.extend([
        (l.col_income, 16.0),
        (l.col_expense, 16.0),
        (l.col_code, 9.0),
    ]);
    let last_col = (headers.len() - 1) as ColNum;
    let income_col = last_col - 2;
    let expense_col = last_col - 1;

    for (i, (name, width)) in headers.iter().enumerate() {
        let col = i as ColNum;
        ws.write_string_with_format(0, col, *name, &f.header)?;
        ws.set_column_width(col, *width)?;
    }

    for (i, t) in txs.iter().enumerate() {
        let row = (i + 1) as RowNum;
        ws.write_datetime_with_format(row, 0, excel_date(t.occurred_on)?, &f.date)?;
        ws.write_string(row, 1, kind_label(opts.lang, t.kind))?;
        let cat = t
            .category
            .as_ref()
            .map_or(l.no_category, |c| c.name.as_str());
        write_text(ws, row, 2, cat, f)?;
        write_text(ws, row, 3, &t.note, f)?;
        write_text(ws, row, 4, &t.wallet.name, f)?;
        if opts.shared {
            write_text(ws, row, 5, &t.created_by.display_name, f)?;
        }
        let amount_col = match t.kind {
            TxKind::Income => income_col,
            TxKind::Expense => expense_col,
        };
        ws.write_number_with_format(row, amount_col, t.amount as f64, &f.money)?;
        ws.write_string(row, last_col, t.short_id.to_uppercase())?;
    }

    let total_row = (txs.len() + 1) as RowNum;
    ws.write_string_with_format(total_row, 0, l.total, &f.total_label)?;
    for col in 1..=last_col {
        ws.write_blank(total_row, col, &f.total_blank)?;
    }
    for (col, value) in [(income_col, summary.income), (expense_col, summary.expense)] {
        if txs.is_empty() {
            ws.write_number_with_format(total_row, col, 0.0, &f.total_money)?;
        } else {
            let letter = column_number_to_name(col);
            let formula = Formula::new(format!("=SUM({letter}2:{letter}{total_row})"))
                .set_result(value.to_string());
            ws.write_formula_with_format(total_row, col, formula, &f.total_money)?;
        }
    }

    ws.set_freeze_panes(1, 0)?;
    ws.autofilter(0, 0, (txs.len() as RowNum).max(1), last_col)?;
    Ok(())
}

fn write_summary(
    ws: &mut Worksheet,
    s: &ExportSummary,
    opts: &ExportOptions,
    f: &Formats,
) -> Result<()> {
    ws.set_column_width(0, 26.0)?;
    ws.set_column_width(1, 44.0)?;
    ws.set_column_width(2, 12.0)?;
    let lang = opts.lang;
    let l = labels(lang);

    ws.write_string_with_format(0, 0, l.summary_title, &f.title)?;

    let info = [
        (l.period, period_label(lang, opts.from, opts.to)),
        (l.active_filters, opts.filters.clone()),
        (
            l.generated,
            timestamp_label(lang, opts.generated_at, &opts.timezone),
        ),
    ];
    let mut row: RowNum = 2;
    for (label, value) in &info {
        ws.write_string_with_format(row, 0, *label, &f.bold)?;
        write_text(ws, row, 1, value, f)?;
        row += 1;
    }

    row += 1;
    let money = [
        (l.total_income, s.income),
        (l.total_expense, s.expense),
        (l.net, s.income - s.expense),
    ];
    for (label, value) in money {
        ws.write_string_with_format(row, 0, label, &f.bold)?;
        ws.write_number_with_format(row, 1, value as f64, &f.money)?;
        row += 1;
    }
    ws.write_string_with_format(row, 0, l.tx_count, &f.bold)?;
    ws.write_number_with_format(row, 1, s.count as f64, &f.count)?;
    row += 1;
    if opts.truncated {
        let n = thousands(lang, MAX_ROWS);
        let note = match lang {
            Lang::Id => format!("Hanya {n} transaksi terbaru yang diekspor."),
            Lang::En => format!("Only the latest {n} transactions were exported."),
        };
        ws.write_string_with_format(row, 0, note, &f.note)?;
        row += 1;
    }

    row += 1;
    row = write_category_table(
        ws,
        row,
        l.expense_by_category,
        &s.expense_by_category,
        lang,
        f,
    )?;
    row += 1;
    write_category_table(
        ws,
        row,
        l.income_by_category,
        &s.income_by_category,
        lang,
        f,
    )?;
    Ok(())
}

/// Writes a titled table starting at `row`; returns the next free row.
fn write_category_table(
    ws: &mut Worksheet,
    mut row: RowNum,
    title: &str,
    items: &[CategoryTotal],
    lang: Lang,
    f: &Formats,
) -> Result<RowNum> {
    let l = labels(lang);
    ws.write_string_with_format(row, 0, title, &f.bold)?;
    row += 1;
    for (col, h) in [l.col_category, l.amount, l.share].iter().enumerate() {
        ws.write_string_with_format(row, col as ColNum, *h, &f.header)?;
    }
    row += 1;
    if items.is_empty() {
        ws.write_string_with_format(row, 0, l.no_data, &f.note)?;
        return Ok(row + 1);
    }
    for item in items {
        write_text(ws, row, 0, &item.name, f)?;
        ws.write_number_with_format(row, 1, item.amount as f64, &f.money)?;
        ws.write_number_with_format(row, 2, item.share, &f.percent)?;
        row += 1;
    }
    Ok(row)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
    use chrono::{DateTime, NaiveDate, Utc};

    use super::*;
    use crate::domain::{
        transactions::{CategoryBrief, UserBrief, WalletBrief},
        types::Source,
    };

    fn tx(id: i64, kind: TxKind, amount: i64, cat: Option<(i64, &str)>, note: &str) -> TxView {
        TxView {
            id,
            short_id: format!("ab{id:03}"),
            kind,
            amount,
            note: note.to_string(),
            occurred_on: NaiveDate::from_ymd_opt(2026, 12, 20 - id as u32).unwrap(),
            source: Source::Web,
            category: cat.map(|(id, name)| CategoryBrief {
                id,
                name: name.to_string(),
                icon: "x".into(),
                color: "#000".into(),
            }),
            wallet: WalletBrief {
                id: 1,
                name: "Tunai".into(),
            },
            created_by: UserBrief {
                id: 7,
                display_name: "Rina".into(),
            },
            created_at: Utc::now(),
        }
    }

    fn sample() -> Vec<TxView> {
        vec![
            tx(1, TxKind::Expense, 18_000, Some((10, "Makanan")), "kopi"),
            tx(2, TxKind::Income, 5_000_000, Some((20, "Gaji")), "gaji"),
            tx(
                3,
                TxKind::Expense,
                50_000,
                None,
                "=HYPERLINK(\"http://x\",\"klik\")",
            ),
            tx(4, TxKind::Expense, 2_000, Some((10, "Makanan")), "-teh"),
        ]
    }

    fn opts(shared: bool) -> ExportOptions {
        ExportOptions {
            shared,
            truncated: false,
            from: NaiveDate::from_ymd_opt(2026, 12, 1),
            to: NaiveDate::from_ymd_opt(2026, 12, 31),
            filters: "Tidak ada".into(),
            generated_at: DateTime::parse_from_rfc3339("2026-12-24T07:05:00Z")
                .unwrap()
                .with_timezone(&Utc),
            timezone: "Asia/Jakarta".into(),
            lang: Lang::Id,
        }
    }

    fn open(bytes: Vec<u8>) -> Xlsx<Cursor<Vec<u8>>> {
        open_workbook_from_rs(Cursor::new(bytes)).expect("valid xlsx")
    }

    fn s(d: &Data) -> String {
        match d {
            Data::String(s) => s.clone(),
            other => panic!("expected string, got {other:?}"),
        }
    }

    fn num(d: &Data) -> f64 {
        match d {
            Data::Float(v) => *v,
            Data::Int(v) => *v as f64,
            other => panic!("expected number, got {other:?}"),
        }
    }

    #[test]
    fn transactions_sheet_shared() {
        let txs = sample();
        let summary = ExportSummary::from_rows(&txs, Lang::Id);
        let mut wb = open(build_workbook(&txs, &[], &summary, &opts(true)).unwrap());
        assert_eq!(wb.sheet_names(), vec!["Transaksi", "Ringkasan"]);
        let r = wb.worksheet_range("Transaksi").unwrap();
        let headers: Vec<String> = (0..9).map(|c| s(r.get((0, c)).unwrap())).collect();
        assert_eq!(
            headers,
            [
                "Tanggal",
                "Jenis",
                "Kategori",
                "Catatan",
                "Kantong",
                "Dicatat oleh",
                "Pemasukan",
                "Pengeluaran",
                "Kode"
            ]
        );
        // Date cell is a real Excel date.
        match r.get((1, 0)).unwrap() {
            Data::DateTime(dt) => {
                let epoch = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap();
                let want = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
                assert_eq!(dt.as_f64(), (want - epoch).num_days() as f64);
            }
            other => panic!("expected date, got {other:?}"),
        }
        assert_eq!(s(r.get((1, 1)).unwrap()), "Pengeluaran");
        assert_eq!(s(r.get((1, 5)).unwrap()), "Rina");
        assert_eq!(num(r.get((1, 7)).unwrap()), 18_000.0);
        assert_eq!(r.get((1, 6)), Some(&Data::Empty));
        assert_eq!(num(r.get((2, 6)).unwrap()), 5_000_000.0);
        assert_eq!(s(r.get((3, 2)).unwrap()), "Tanpa kategori");
        assert_eq!(s(r.get((1, 8)).unwrap()), "AB001");
        // Total row: label + SUM formulas with cached results.
        assert_eq!(s(r.get((5, 0)).unwrap()), "Total");
        assert_eq!(num(r.get((5, 6)).unwrap()), 5_000_000.0);
        assert_eq!(num(r.get((5, 7)).unwrap()), 70_000.0);
        let formulas = wb.worksheet_formula("Transaksi").unwrap();
        let fs: Vec<&String> = formulas.used_cells().map(|(_, _, v)| v).collect();
        assert!(fs.iter().any(|f| f.as_str() == "SUM(G2:G5)"), "{fs:?}");
        assert!(fs.iter().any(|f| f.as_str() == "SUM(H2:H5)"), "{fs:?}");
        assert_eq!(fs.len(), 2, "only the total cells may be formulas");
    }

    #[test]
    fn personal_group_has_no_recorder_column() {
        let txs = sample();
        let summary = ExportSummary::from_rows(&txs, Lang::Id);
        let mut wb = open(build_workbook(&txs, &[], &summary, &opts(false)).unwrap());
        let r = wb.worksheet_range("Transaksi").unwrap();
        let headers: Vec<String> = (0..8).map(|c| s(r.get((0, c)).unwrap())).collect();
        assert!(!headers.iter().any(|h| h == "Dicatat oleh"));
        assert_eq!(headers[5], "Pemasukan");
        assert_eq!(headers[7], "Kode");
        assert_eq!(r.width(), 8);
        let formulas = wb.worksheet_formula("Transaksi").unwrap();
        assert!(formulas
            .used_cells()
            .any(|(_, _, f)| f.as_str() == "SUM(F2:F5)"));
    }

    #[test]
    fn formula_injection_stays_literal() {
        let txs = sample();
        let summary = ExportSummary::from_rows(&txs, Lang::Id);
        let bytes = build_workbook(&txs, &[], &summary, &opts(true)).unwrap();
        let mut wb = open(bytes);
        let r = wb.worksheet_range("Transaksi").unwrap();
        assert_eq!(
            s(r.get((3, 3)).unwrap()),
            "=HYPERLINK(\"http://x\",\"klik\")"
        );
        assert_eq!(s(r.get((4, 3)).unwrap()), "-teh");
        let formulas = wb.worksheet_formula("Transaksi").unwrap();
        assert!(!formulas
            .used_cells()
            .any(|(_, _, f)| f.contains("HYPERLINK")));
        assert!(looks_like_formula("=1+1"));
        assert!(looks_like_formula("@SUM(A1)"));
        assert!(looks_like_formula("\tx"));
        assert!(!looks_like_formula("kopi"));
    }

    #[test]
    fn summary_sheet() {
        let txs = sample();
        let summary = ExportSummary::from_rows(&txs, Lang::Id);
        assert_eq!(summary.expense, 70_000);
        assert_eq!(summary.expense_by_category[0].name, "Tanpa kategori");
        assert_eq!(summary.expense_by_category[1].amount, 20_000);
        let mut o = opts(true);
        o.truncated = true;
        o.filters = "Jenis: Pengeluaran; Cari: =cmd".into();
        let mut wb = open(build_workbook(&txs, &[], &summary, &o).unwrap());
        let r = wb.worksheet_range("Ringkasan").unwrap();
        let find = |label: &str| -> usize {
            (0..r.height())
                .find(|&i| r.get((i, 0)) == Some(&Data::String(label.into())))
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        assert_eq!(s(r.get((0, 0)).unwrap()), "Ringkasan kemanaduit.id");
        assert_eq!(
            s(r.get((find("Periode"), 1)).unwrap()),
            "1 Desember 2026 – 31 Desember 2026"
        );
        assert_eq!(
            s(r.get((find("Filter aktif"), 1)).unwrap()),
            "Jenis: Pengeluaran; Cari: =cmd"
        );
        assert_eq!(
            s(r.get((find("Dibuat"), 1)).unwrap()),
            "24 Desember 2026 14:05 (Asia/Jakarta)"
        );
        assert_eq!(
            num(r.get((find("Total Pemasukan"), 1)).unwrap()),
            5_000_000.0
        );
        assert_eq!(
            num(r.get((find("Total Pengeluaran"), 1)).unwrap()),
            70_000.0
        );
        assert_eq!(num(r.get((find("Selisih"), 1)).unwrap()), 4_930_000.0);
        assert_eq!(num(r.get((find("Jumlah transaksi"), 1)).unwrap()), 4.0);
        find("Hanya 10.000 transaksi terbaru yang diekspor.");
        let t = find("Pengeluaran per Kategori");
        assert_eq!(s(r.get((t + 1, 0)).unwrap()), "Kategori");
        assert_eq!(s(r.get((t + 2, 0)).unwrap()), "Tanpa kategori");
        assert!((num(r.get((t + 2, 2)).unwrap()) - 50.0 / 70.0).abs() < 1e-9);
        assert_eq!(s(r.get((t + 3, 0)).unwrap()), "Makanan");
        let i = find("Pemasukan per Kategori");
        assert_eq!(s(r.get((i + 2, 0)).unwrap()), "Gaji");
        assert_eq!(num(r.get((i + 2, 2)).unwrap()), 1.0);
    }

    #[test]
    fn empty_export_is_valid() {
        let summary = ExportSummary::from_rows(&[], Lang::Id);
        let mut o = opts(false);
        o.from = None;
        o.to = None;
        let mut wb = open(build_workbook(&[], &[], &summary, &o).unwrap());
        let r = wb.worksheet_range("Transaksi").unwrap();
        assert_eq!(s(r.get((1, 0)).unwrap()), "Total");
        let r = wb.worksheet_range("Ringkasan").unwrap();
        assert_eq!(s(r.get((2, 1)).unwrap()), "Semua waktu");
    }

    #[test]
    fn english_workbook() {
        let txs = sample();
        let summary = ExportSummary::from_rows(&txs, Lang::En);
        let mut o = opts(true);
        o.lang = Lang::En;
        o.truncated = true;
        let mut wb = open(build_workbook(&txs, &[], &summary, &o).unwrap());
        assert_eq!(wb.sheet_names(), vec!["Transactions", "Summary"]);
        let r = wb.worksheet_range("Transactions").unwrap();
        let headers: Vec<String> = (0..9).map(|c| s(r.get((0, c)).unwrap())).collect();
        assert_eq!(
            headers,
            [
                "Date",
                "Type",
                "Category",
                "Note",
                "Wallet",
                "Recorded by",
                "Income",
                "Expense",
                "Code"
            ]
        );
        assert_eq!(s(r.get((1, 1)).unwrap()), "Expense");
        assert_eq!(s(r.get((2, 1)).unwrap()), "Income");
        assert_eq!(s(r.get((3, 2)).unwrap()), "Uncategorized");
        assert_eq!(s(r.get((5, 0)).unwrap()), "Total");
        let r = wb.worksheet_range("Summary").unwrap();
        let find = |label: &str| -> usize {
            (0..r.height())
                .find(|&i| r.get((i, 0)) == Some(&Data::String(label.into())))
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        assert_eq!(s(r.get((0, 0)).unwrap()), "kemanaduit.id Summary");
        assert_eq!(
            s(r.get((find("Period"), 1)).unwrap()),
            "1 December 2026 – 31 December 2026"
        );
        assert_eq!(
            s(r.get((find("Generated"), 1)).unwrap()),
            "24 December 2026 14:05 (Asia/Jakarta)"
        );
        assert_eq!(num(r.get((find("Net"), 1)).unwrap()), 4_930_000.0);
        assert_eq!(
            num(r.get((find("Number of transactions"), 1)).unwrap()),
            4.0
        );
        find("Total Income");
        find("Total Expenses");
        find("Only the latest 10,000 transactions were exported.");
        let t = find("Expenses by Category");
        assert_eq!(s(r.get((t + 1, 0)).unwrap()), "Category");
        assert_eq!(s(r.get((t + 1, 1)).unwrap()), "Amount");
        assert_eq!(s(r.get((t + 1, 2)).unwrap()), "Share");
        assert_eq!(s(r.get((t + 2, 0)).unwrap()), "Uncategorized");
        find("Income by Category");
    }
}
