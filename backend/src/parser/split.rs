//! Split-bill phrases: "makan 300rb dibagi 3", "/patungan makan 300rb andi budi",
//! "/patungan kado 450rb sama andi, citra", "dinner 300k split 3".

/// Who shares the bill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sharers {
    /// "dibagi 3": the payer plus N−1 unnamed people.
    Count(usize),
    /// Named people besides the payer.
    Names(Vec<String>),
}

const COUNT_WORDS: &[&str] = &["dibagi", "bagi", "split", "patungan", "dibagi2"];
const WITH_WORDS: &[&str] = &["sama", "dengan", "dgn", "bareng", "with", "and", "&"];

/// "… dibagi 3" / "… split 3" / "… patungan 3 orang" → (rest, 3).
pub fn count_phrase(text: &str) -> Option<(String, usize)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    for i in 0..words.len().saturating_sub(1) {
        if !COUNT_WORDS.contains(&words[i].to_lowercase().as_str()) {
            continue;
        }
        let mut end = i + 2;
        let n: usize = words[i + 1].parse().ok()?;
        if !(2..=21).contains(&n) {
            return None;
        }
        if words
            .get(end)
            .is_some_and(|w| matches!(w.to_lowercase().as_str(), "orang" | "people" | "org"))
        {
            end += 1;
        }
        let rest: Vec<&str> = words[..i].iter().chain(&words[end..]).copied().collect();
        return Some((rest.join(" "), n));
    }
    None
}

/// Splits `/patungan` arguments into the bill part (item + amount) and the
/// sharers. Names come after the amount: "makan 300rb andi budi" or
/// "makan 300rb sama andi, budi". `amount_end` is the index of the word just
/// after the amount (found by the caller's amount parser).
pub fn names_after(words: &[&str], amount_end: usize) -> Vec<String> {
    words[amount_end.min(words.len())..]
        .iter()
        .flat_map(|w| w.split(','))
        .map(str::trim)
        .filter(|w| !w.is_empty() && !WITH_WORDS.contains(&w.to_lowercase().as_str()))
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert_eq!(
            count_phrase("makan 300rb dibagi 3"),
            Some(("makan 300rb".into(), 3))
        );
        assert_eq!(
            count_phrase("Dinner 300k split 4 people"),
            Some(("Dinner 300k".into(), 4))
        );
        assert_eq!(
            count_phrase("pizza 200rb patungan 2 orang"),
            Some(("pizza 200rb".into(), 2))
        );
        assert_eq!(count_phrase("makan 300rb dibagi dua"), None);
        assert_eq!(count_phrase("makan 300rb dibagi 1"), None);
        assert_eq!(count_phrase("makan 300rb"), None);
    }

    #[test]
    fn names() {
        let w: Vec<&str> = "makan 300rb sama andi, budi".split_whitespace().collect();
        assert_eq!(names_after(&w, 2), vec!["Andi", "Budi"]);
        let w: Vec<&str> = "kado 450rb andi citra".split_whitespace().collect();
        assert_eq!(names_after(&w, 2), vec!["Andi", "Citra"]);
        let w: Vec<&str> = "kado 450rb".split_whitespace().collect();
        assert!(names_after(&w, 2).is_empty());
    }
}
