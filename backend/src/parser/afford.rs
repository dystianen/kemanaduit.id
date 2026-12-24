//! "Boleh beli sepatu 800rb?" / "can I buy shoes 800k?": an affordability
//! question, not an expense to record.

use super::amount::parse_amount_token;

const STARTERS: [&str; 5] = ["boleh", "bolehkah", "mampu", "sanggup", "bisa"];
const BUY_WORDS: [&str; 4] = ["beli", "membeli", "buy", "afford"];
/// Words dropped from the item name.
const FILLER: [&str; 22] = [
    "ga", "gak", "nggak", "ngga", "enggak", "engga", "tidak", "ya", "nih", "dong", "sih", "harga",
    "harganya", "seharga", "sekitar", "kira", "rp", "a", "an", "the", "for", "aku",
];

fn clean(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Item and amount of a question body ("sepatu 800rb"): the first word that
/// parses as an amount is the price, the other words (minus filler) the item.
pub fn parse_item(text: &str) -> (String, Option<i64>) {
    let mut amount = None;
    let mut item = Vec::new();
    for w in text.split_whitespace() {
        let w = w.trim_end_matches(['?', '!', '.', ',']);
        if amount.is_none() {
            if let Some(a) = parse_amount_token(w) {
                amount = Some(a);
                continue;
            }
        }
        let lower = clean(w);
        if lower.is_empty() || FILLER.contains(&lower.as_str()) {
            continue;
        }
        item.push(w.to_string());
    }
    (item.join(" "), amount)
}

/// Some(body) when `text` asks whether something can be bought: it starts with
/// "boleh"/"bolehkah"/"mampu"/"sanggup"/"bisa" (or "can I") and has "beli" /
/// "buy" / "afford" among its first five words. The body is what follows that word.
pub fn question_body(text: &str) -> Option<String> {
    if text.trim().lines().count() > 1 {
        return None;
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let first = clean(words.first()?);
    let starts = STARTERS.contains(&first.as_str())
        || (first == "can" && words.get(1).is_some_and(|w| clean(w) == "i"));
    if !starts {
        return None;
    }
    let buy = words
        .iter()
        .take(5)
        .position(|w| BUY_WORDS.contains(&clean(w).as_str()))?;
    Some(words[buy + 1..].join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions() {
        assert_eq!(
            question_body("Boleh beli sepatu 800rb?").as_deref(),
            Some("sepatu 800rb?")
        );
        assert_eq!(
            question_body("boleh ga beli hp baru 5jt").as_deref(),
            Some("hp baru 5jt")
        );
        assert_eq!(
            question_body("can I buy shoes 800k?").as_deref(),
            Some("shoes 800k?")
        );
        assert_eq!(
            question_body("can i afford a phone 5m").as_deref(),
            Some("a phone 5m")
        );
        assert_eq!(question_body("beli sepatu 800rb"), None);
        assert_eq!(question_body("bisa bayar listrik 200rb"), None);
        assert_eq!(question_body("boleh beli sepatu 800rb\nkopi 5rb"), None);
    }

    #[test]
    fn items() {
        assert_eq!(
            parse_item("sepatu 800rb?"),
            ("sepatu".to_string(), Some(800_000))
        );
        assert_eq!(
            parse_item("hp baru harganya 5,5jt ga?"),
            ("hp baru".to_string(), Some(5_500_000))
        );
        assert_eq!(
            parse_item("a phone 5m"),
            ("phone".to_string(), Some(5_000_000))
        );
        assert_eq!(parse_item("sepatu"), ("sepatu".to_string(), None));
    }
}
