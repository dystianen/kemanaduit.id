//! Transfer between wallets from chat text:
//! "transfer 500rb dari bca ke gopay admin 2500", "tf 1jt bca ke mandiri",
//! "topup gopay 100rb dari bca", "tarik tunai 300rb bca".

use super::{
    amount::parse_amount_token,
    matcher::{find_phrase, phrase_tokens, tokenize},
    WalletRef,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TransferIntent {
    pub amount: Option<i64>,
    pub fee: i64,
    pub from: Option<i64>,
    pub to: Option<i64>,
    /// "tarik (tunai)": the destination is the cash wallet unless one is named.
    pub cash_out: bool,
    /// "topup X": the single wallet named without "dari"/"ke" is the destination.
    pub top_up: bool,
    pub note: String,
}

const TRIGGERS: [&str; 9] = [
    "transfer",
    "tf",
    "trf",
    "pindah",
    "pindahin",
    "pindahkan",
    "topup",
    "tarik",
    "isi",
];
const FEE_WORDS: [&str; 3] = ["admin", "fee", "biaya"];
const FROM_WORDS: [&str; 2] = ["dari", "from"];
const TO_WORDS: [&str; 3] = ["ke", "to", "into"];
/// Words dropped from the note.
const FILLER: [&str; 13] = [
    "dari", "from", "ke", "to", "into", "tunai", "cash", "top", "up", "saldo", "rp", "sebesar",
    "uang",
];

fn first_word(text: &str) -> String {
    text.split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Whether free chat text asks for a transfer (it starts with a trigger word).
/// "isi" alone is too common ("isi bensin"), so it only counts with "saldo"
/// ("isi saldo gopay 100rb").
pub fn looks_like_transfer(text: &str) -> bool {
    let lower = text.trim().to_lowercase();
    if lower.lines().count() > 1 {
        return false;
    }
    let first = first_word(&lower);
    if first == "isi" {
        return lower.split_whitespace().nth(1) == Some("saldo");
    }
    if first == "top" {
        return lower.split_whitespace().nth(1) == Some("up");
    }
    TRIGGERS.contains(&first.as_str())
}

pub fn parse_transfer(text: &str, wallets: &[WalletRef]) -> TransferIntent {
    let mut intent = TransferIntent::default();
    let first = first_word(text);
    intent.cash_out = first == "tarik";
    intent.top_up = matches!(first.as_str(), "topup" | "top" | "isi");

    // Pull out the amounts first, by whitespace words: "1,5jt" stays one word.
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let lower = w
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        // "tarik tunai": "tunai" describes the action, it is not the source wallet.
        if intent.cash_out && i == 1 && matches!(lower.as_str(), "tunai" | "cash") {
            i += 1;
            continue;
        }
        if FEE_WORDS.contains(&lower.as_str()) {
            // "biaya admin 2500", "admin 2500", "fee 2.5k"
            let mut j = i + 1;
            if lower == "biaya"
                && words
                    .get(j)
                    .is_some_and(|n| n.eq_ignore_ascii_case("admin"))
            {
                j += 1;
            }
            if let Some(fee) = words.get(j).and_then(|n| parse_amount_token(n)) {
                intent.fee = fee;
                i = j + 1;
                continue;
            }
        }
        if intent.amount.is_none() {
            if let Some(a) = parse_amount_token(w) {
                intent.amount = Some(a);
                i += 1;
                continue;
            }
        }
        kept.push(w);
        i += 1;
    }
    let rest = kept.join(" ");
    let tokens = tokenize(&rest);

    // Wallet mentions, longest phrase first, without overlaps.
    let mut found: Vec<(usize, usize, i64)> = Vec::new(); // (start, len, id)
    for w in wallets {
        for name in std::iter::once(&w.name).chain(w.aliases.iter()) {
            let phrase = phrase_tokens(name);
            let mut offset = 0;
            while let Some(pos) = find_phrase(&tokens[offset..], &phrase) {
                found.push((offset + pos, phrase.len(), w.id));
                offset += pos + 1;
            }
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut mentions: Vec<(usize, usize, i64)> = Vec::new();
    for m in found {
        let overlaps = mentions.last().is_some_and(|last| m.0 < last.0 + last.1);
        if !overlaps {
            mentions.push(m);
        }
    }

    // "dari X" sets the source, "ke X" the destination; the rest fill the gaps
    // in order (source first, unless this is a top-up).
    let mut loose = Vec::new();
    for &(start, _, id) in &mentions {
        let before = start
            .checked_sub(1)
            .map(|p| tokens[p].text.as_str())
            .unwrap_or("");
        if FROM_WORDS.contains(&before) && intent.from.is_none() {
            intent.from = Some(id);
        } else if TO_WORDS.contains(&before) && intent.to.is_none() {
            intent.to = Some(id);
        } else {
            loose.push(id);
        }
    }
    for id in loose {
        let to_first = intent.top_up && intent.to.is_none();
        if to_first {
            intent.to = Some(id);
        } else if intent.from.is_none() {
            intent.from = Some(id);
        } else if intent.to.is_none() {
            intent.to = Some(id);
        }
    }

    let covered = |idx: usize| mentions.iter().any(|m| idx >= m.0 && idx < m.0 + m.1);
    let note: Vec<&str> = tokens
        .iter()
        .enumerate()
        .filter(|(idx, t)| {
            !covered(*idx)
                && !TRIGGERS.contains(&t.text.as_str())
                && !FILLER.contains(&t.text.as_str())
        })
        .map(|(_, t)| &rest[t.span.clone()])
        .collect();
    let note = note.join(" ");
    let mut chars = note.chars();
    intent.note = match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    };
    intent
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wallets() -> Vec<WalletRef> {
        let w = |id, name: &str, aliases: &[&str]| WalletRef {
            id,
            name: name.into(),
            aliases: aliases.iter().map(|s| s.to_string()).collect(),
        };
        vec![
            w(1, "Cash", &["tunai", "dompet"]),
            w(2, "BCA", &[]),
            w(3, "GoPay", &["gopay", "gojek"]),
            w(4, "Bank Jago", &["jago"]),
        ]
    }

    #[test]
    fn detects_trigger_words() {
        assert!(looks_like_transfer("transfer 500rb bca ke gopay"));
        assert!(looks_like_transfer("Tf 1jt bca ke jago"));
        assert!(looks_like_transfer("top up gopay 50rb"));
        assert!(looks_like_transfer("isi saldo gopay 100rb"));
        assert!(!looks_like_transfer("isi bensin 20rb"));
        assert!(!looks_like_transfer("makan 20rb"));
        assert!(!looks_like_transfer("transfer 1jt bca ke gopay\nkopi 5rb"));
    }

    #[test]
    fn from_and_to_with_words() {
        let t = parse_transfer("transfer 500rb dari bca ke gopay", &wallets());
        assert_eq!(t.amount, Some(500_000));
        assert_eq!((t.from, t.to), (Some(2), Some(3)));
        assert_eq!(t.fee, 0);
        assert_eq!(t.note, "");
    }

    #[test]
    fn reversed_order_and_fee() {
        let t = parse_transfer("pindah ke bank jago dari bca 1,5jt admin 2500", &wallets());
        assert_eq!(t.amount, Some(1_500_000));
        assert_eq!((t.from, t.to), (Some(2), Some(4)));
        assert_eq!(t.fee, 2_500);
    }

    #[test]
    fn loose_wallets_go_source_then_destination() {
        let t = parse_transfer("tf 1jt bca jago biaya admin 6500 bayar kos", &wallets());
        assert_eq!((t.from, t.to), (Some(2), Some(4)));
        assert_eq!(t.fee, 6_500);
        assert_eq!(t.note, "Bayar kos");
    }

    #[test]
    fn cash_out_and_top_up() {
        let t = parse_transfer("tarik tunai 300rb bca", &wallets());
        assert!(t.cash_out);
        assert_eq!((t.from, t.to), (Some(2), None));
        assert_eq!(t.amount, Some(300_000));

        let t = parse_transfer("topup gopay 100rb dari bca", &wallets());
        assert_eq!((t.from, t.to), (Some(2), Some(3)));
        let t = parse_transfer("top up gopay 100rb", &wallets());
        assert_eq!((t.from, t.to), (None, Some(3)));
    }

    #[test]
    fn missing_parts_stay_empty() {
        let t = parse_transfer("transfer masuk 500rb", &wallets());
        assert_eq!(t.amount, Some(500_000));
        assert_eq!((t.from, t.to), (None, None));
    }
}
