//! Parser pesan: pemisahan item, nominal, kantong, kategori, catatan.

pub mod afford;
pub mod amount;
pub mod group_tag;
pub mod matcher;
pub mod recurring;
pub mod split;
pub mod transfer;

use serde::{Deserialize, Serialize};

use crate::domain::types::TxKind;
use amount::extract_amount;
use matcher::{find_phrase, phrase_tokens, tokenize, Token};

#[derive(Debug, Clone)]
pub struct CategoryRef {
    pub id: i64,
    pub kind: TxKind,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct WalletRef {
    pub id: i64,
    pub name: String,
    pub aliases: Vec<String>,
}

pub struct ParseContext<'a> {
    pub categories: &'a [CategoryRef],
    pub wallets: &'a [WalletRef],
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ParsedTx {
    pub kind: TxKind,
    pub amount: i64,
    pub note: String,
    pub category_id: Option<i64>,
    pub wallet_id: Option<i64>,
    // No `raw` field: the original message text is never stored, not even in
    // pending prompt payloads. Legacy payloads with `raw` still deserialize.
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseOutcome {
    Parsed(ParsedTx),
    NoAmount { raw: String },
}

// Indonesian and English: the parser does not depend on the user's language.
const WALLET_CONNECTORS: [&str; 9] = [
    "pake", "pakai", "via", "dari", "pk", "dengan", "with", "from", "using",
];
const STOPWORDS: [&str; 22] = [
    "bayar", "beli", "buat", "untuk", "di", "ke", "dan", "yang", "pake", "pakai", "sama", "the",
    "pay", "for", "and", "with", "via", "from", "to", "using", "dari", "dengan",
];

/// Pisah per baris, lalu per koma yang tidak diapit dua digit ("1,5jt").
fn split_items(text: &str) -> Vec<String> {
    let mut items = Vec::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut current = String::new();
        for (i, &c) in chars.iter().enumerate() {
            let between_digits = c == ','
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit());
            if c == ',' && !between_digits {
                items.push(std::mem::take(&mut current));
            } else {
                current.push(c);
            }
        }
        items.push(current);
    }
    items
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Cari kantong: kecocokan dengan token terbanyak, lalu yang paling awal.
/// Mengembalikan (wallet_id, rentang indeks token yang dibuang).
fn match_wallet(tokens: &[Token], wallets: &[WalletRef]) -> Option<(i64, std::ops::Range<usize>)> {
    let mut best: Option<(i64, usize, usize)> = None; // (id, start, len)
    for w in wallets {
        for name in std::iter::once(&w.name).chain(w.aliases.iter()) {
            let phrase = phrase_tokens(name);
            let Some(start) = find_phrase(tokens, &phrase) else {
                continue;
            };
            let better = match best {
                None => true,
                Some((_, bs, bl)) => phrase.len() > bl || (phrase.len() == bl && start < bs),
            };
            if better {
                best = Some((w.id, start, phrase.len()));
            }
        }
    }
    best.map(|(id, start, len)| {
        let from = if start > 0 && WALLET_CONNECTORS.contains(&tokens[start - 1].text.as_str()) {
            start - 1
        } else {
            start
        };
        (id, from..start + len)
    })
}

/// Cocokkan kategori: token terbanyak, lalu karakter terpanjang, lalu id terkecil.
fn match_category(tokens: &[Token], cats: &[CategoryRef], plus: bool) -> Option<(i64, TxKind)> {
    let mut best: Option<(usize, usize, i64, TxKind)> = None; // (tokens, chars, id, kind)
    for c in cats {
        if plus && c.kind == TxKind::Expense {
            continue;
        }
        for kw in &c.keywords {
            let phrase = phrase_tokens(kw);
            if find_phrase(tokens, &phrase).is_none() {
                continue;
            }
            let chars: usize = phrase.iter().map(|p| p.chars().count()).sum();
            let cand = (phrase.len(), chars, c.id, c.kind);
            let better = match best {
                None => true,
                Some((bt, bc, bid, _)) => {
                    (cand.0, cand.1, std::cmp::Reverse(cand.2)) > (bt, bc, std::cmp::Reverse(bid))
                }
            };
            if better {
                best = Some(cand);
            }
        }
    }
    best.map(|(_, _, id, kind)| (id, kind))
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn parse_item(item: &str, ctx: &ParseContext) -> ParseOutcome {
    let (plus, body) = match item.strip_prefix('+') {
        Some(rest) => (true, rest.trim()),
        None => (false, item),
    };
    let Some((amount, rest)) = extract_amount(body) else {
        return ParseOutcome::NoAmount {
            raw: item.to_string(),
        };
    };

    let tokens = tokenize(&rest);
    let wallet = match_wallet(&tokens, ctx.wallets);
    let removed = wallet.as_ref().map(|(_, r)| r.clone()).unwrap_or(0..0);

    // Kategori dicocokkan pada token yang tersisa (tanpa kantong).
    let remaining: Vec<Token> = tokens
        .iter()
        .enumerate()
        .filter(|(i, _)| !removed.contains(i))
        .map(|(_, t)| t.clone())
        .collect();
    let category = match_category(&remaining, ctx.categories, plus);

    // Kosongkan token kantong dari teks, lalu rapikan.
    let mut note_src = rest.clone();
    for t in tokens
        .iter()
        .enumerate()
        .filter(|(i, _)| removed.contains(i))
    {
        let len = t.1.span.len();
        note_src.replace_range(t.1.span.clone(), &" ".repeat(len));
    }
    let collapsed = note_src.split_whitespace().collect::<Vec<_>>().join(" ");
    let note = capitalize_first(collapsed.trim_matches(|c: char| !c.is_alphanumeric()));

    let (kind, category_id) = match category {
        Some((id, kind)) => (kind, Some(id)),
        None if plus => (TxKind::Income, None),
        None => (TxKind::Expense, None),
    };
    ParseOutcome::Parsed(ParsedTx {
        kind,
        amount,
        note,
        category_id,
        wallet_id: wallet.map(|(id, _)| id),
    })
}

pub fn parse_message(text: &str, ctx: &ParseContext) -> Vec<ParseOutcome> {
    split_items(text)
        .iter()
        .map(|item| parse_item(item, ctx))
        .collect()
}

/// Kata kunci yang layak dipelajari dari catatan, atau `None` kalau kosong.
/// Wallet named anywhere in `text` (name or alias), e.g. a photo caption.
pub fn wallet_in(text: &str, wallets: &[WalletRef]) -> Option<i64> {
    match_wallet(&tokenize(text), wallets).map(|(id, _)| id)
}

/// Expense category whose keyword appears in `text` (e.g. a merchant name).
pub fn category_in(text: &str, cats: &[CategoryRef]) -> Option<i64> {
    match match_category(&tokenize(text), cats, false) {
        Some((id, TxKind::Expense)) => Some(id),
        _ => None,
    }
}

/// Best category of the given kind whose keywords appear in `text`.
pub fn category_for(text: &str, kind: TxKind, cats: &[CategoryRef]) -> Option<i64> {
    let of_kind: Vec<CategoryRef> = cats.iter().filter(|c| c.kind == kind).cloned().collect();
    match_category(&tokenize(text), &of_kind, false).map(|(id, _)| id)
}

pub fn learnable_keyword(note: &str, ctx: &ParseContext) -> Option<String> {
    let wallet_tokens: Vec<String> = ctx
        .wallets
        .iter()
        .flat_map(|w| std::iter::once(&w.name).chain(w.aliases.iter()))
        .flat_map(|n| phrase_tokens(n))
        .collect();
    let kept: Vec<String> = tokenize(note)
        .into_iter()
        .map(|t| t.text)
        .filter(|t| !STOPWORDS.contains(&t.as_str()) && !wallet_tokens.contains(t))
        .collect();
    if kept.is_empty() {
        None
    } else {
        Some(kept.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cats() -> Vec<CategoryRef> {
        let c = |id, kind, kws: &[&str]| CategoryRef {
            id,
            kind,
            keywords: kws.iter().map(|s| s.to_string()).collect(),
        };
        vec![
            c(1, TxKind::Expense, &["makan", "kopi", "nasi padang"]),
            c(2, TxKind::Expense, &["parkir", "bensin"]),
            c(3, TxKind::Income, &["gaji"]),
            c(4, TxKind::Income, &["jual"]),
            c(5, TxKind::Expense, &["air", "listrik"]),
        ]
    }

    fn wallets() -> Vec<WalletRef> {
        vec![
            WalletRef {
                id: 10,
                name: "Tunai".into(),
                aliases: vec!["tunai".into(), "cash".into()],
            },
            WalletRef {
                id: 11,
                name: "GoPay".into(),
                aliases: vec!["gopay".into()],
            },
        ]
    }

    fn run(text: &str) -> Vec<ParseOutcome> {
        let (c, w) = (cats(), wallets());
        parse_message(
            text,
            &ParseContext {
                categories: &c,
                wallets: &w,
            },
        )
    }

    fn parsed(o: &ParseOutcome) -> &ParsedTx {
        match o {
            ParseOutcome::Parsed(p) => p,
            other => panic!("expected Parsed, got {other:?}"),
        }
    }

    fn check(o: &ParseOutcome, kind: TxKind, amount: i64, note: &str, cat: Option<i64>) {
        let p = parsed(o);
        assert_eq!(
            (p.kind, p.amount, p.note.as_str(), p.category_id),
            (kind, amount, note, cat)
        );
    }

    #[test]
    fn two_items_comma() {
        let r = run("kopi 18rb, parkir 5rb");
        assert_eq!(r.len(), 2);
        check(&r[0], TxKind::Expense, 18_000, "Kopi", Some(1));
        check(&r[1], TxKind::Expense, 5_000, "Parkir", Some(2));
    }

    #[test]
    fn decimal_comma_not_split() {
        let r = run("jual lemari 1,5jt");
        assert_eq!(r.len(), 1);
        check(&r[0], TxKind::Income, 1_500_000, "Jual lemari", Some(4));
    }

    #[test]
    fn newline_split() {
        let r = run("kopi 18rb\nbensin 20rb");
        assert_eq!(r.len(), 2);
        check(&r[1], TxKind::Expense, 20_000, "Bensin", Some(2));
    }

    #[test]
    fn wallet_and_connector() {
        let r = run("makan 30rb pake gopay");
        let p = parsed(&r[0]);
        assert_eq!(p.wallet_id, Some(11));
        assert_eq!(p.note, "Makan");
        assert_eq!(p.category_id, Some(1));
    }

    #[test]
    fn no_wallet_is_none() {
        assert_eq!(parsed(&run("kopi 18rb")[0]).wallet_id, None);
    }

    #[test]
    fn plus_forces_income() {
        let r = run("+500rb kopi");
        check(&r[0], TxKind::Income, 500_000, "Kopi", None);
    }

    #[test]
    fn longest_keyword_wins() {
        let r = run("nasi padang makan 20rb");
        assert_eq!(parsed(&r[0]).category_id, Some(1));
    }

    #[test]
    fn more_tokens_beats_more_chars() {
        let c = vec![
            CategoryRef {
                id: 1,
                kind: TxKind::Expense,
                keywords: vec!["kendaraan".into()],
            },
            CategoryRef {
                id: 2,
                kind: TxKind::Expense,
                keywords: vec!["ban motor".into()],
            },
        ];
        let ctx = ParseContext {
            categories: &c,
            wallets: &[],
        };
        let r = parse_message("ganti ban motor kendaraan 50rb", &ctx);
        assert_eq!(parsed(&r[0]).category_id, Some(2));
    }

    #[test]
    fn tie_goes_to_smallest_id() {
        let mk = |id| CategoryRef {
            id,
            kind: TxKind::Expense,
            keywords: vec!["kopi".into()],
        };
        let c = vec![mk(7), mk(3)];
        let ctx = ParseContext {
            categories: &c,
            wallets: &[],
        };
        let r = parse_message("kopi 5rb", &ctx);
        assert_eq!(parsed(&r[0]).category_id, Some(3));
    }

    #[test]
    fn word_boundary() {
        let r = run("airpods 2jt");
        check(&r[0], TxKind::Expense, 2_000_000, "Airpods", None);
    }

    #[test]
    fn no_amount() {
        assert_eq!(
            run("halo bot"),
            vec![ParseOutcome::NoAmount {
                raw: "halo bot".into()
            }]
        );
    }

    #[test]
    fn empty_items_dropped() {
        assert_eq!(run("kopi 5rb,, \n\n").len(), 1);
    }

    #[test]
    fn trailing_punctuation_stripped() {
        let r = run("bayar 25rb.");
        assert_eq!(parsed(&r[0]).note, "Bayar");
    }

    #[test]
    fn parentheses_stripped() {
        let r = run("kopi (18rb)");
        assert_eq!(parsed(&r[0]).note, "Kopi");
    }

    #[test]
    fn empty_note_when_only_amount() {
        assert_eq!(parsed(&run("25rb")[0]).note, "");
    }

    fn en_cats() -> Vec<CategoryRef> {
        vec![
            CategoryRef {
                id: 1,
                kind: TxKind::Expense,
                keywords: vec!["coffee".into(), "lunch".into()],
            },
            CategoryRef {
                id: 3,
                kind: TxKind::Income,
                keywords: vec!["salary".into()],
            },
        ]
    }

    fn run_en(text: &str) -> Vec<ParseOutcome> {
        let (c, w) = (en_cats(), wallets());
        parse_message(
            text,
            &ParseContext {
                categories: &c,
                wallets: &w,
            },
        )
    }

    #[test]
    fn english_messages() {
        check(
            &run_en("coffee 25k")[0],
            TxKind::Expense,
            25_000,
            "Coffee",
            Some(1),
        );
        check(
            &run_en("salary +5m")[0],
            TxKind::Income,
            5_000_000,
            "Salary",
            Some(3),
        );
        check(
            &run_en("+5m salary")[0],
            TxKind::Income,
            5_000_000,
            "Salary",
            Some(3),
        );
        check(
            &run_en("lunch 45 thousand")[0],
            TxKind::Expense,
            45_000,
            "Lunch",
            Some(1),
        );
        let p = parsed(&run_en("lunch 45k with gopay")[0]).clone();
        assert_eq!((p.wallet_id, p.note.as_str()), (Some(11), "Lunch"));
        let p = parsed(&run_en("coffee 18k using cash")[0]).clone();
        assert_eq!((p.wallet_id, p.note.as_str()), (Some(10), "Coffee"));
    }

    #[test]
    fn learnable_english() {
        let (c, w) = (cats(), wallets());
        let ctx = ParseContext {
            categories: &c,
            wallets: &w,
        };
        assert_eq!(
            learnable_keyword("Pay for the gym", &ctx),
            Some("gym".to_string())
        );
        assert_eq!(
            learnable_keyword("paid with gopay", &ctx),
            Some("paid".to_string())
        );
        assert_eq!(learnable_keyword("pay using cash", &ctx), None);
    }

    #[test]
    fn learnable() {
        let (c, w) = (cats(), wallets());
        let ctx = ParseContext {
            categories: &c,
            wallets: &w,
        };
        assert_eq!(
            learnable_keyword("Bayar arisan", &ctx),
            Some("arisan".to_string())
        );
        assert_eq!(learnable_keyword("bayar pake gopay", &ctx), None);
        assert_eq!(
            learnable_keyword("Beli Es Teh", &ctx),
            Some("es teh".to_string())
        );
    }
}
