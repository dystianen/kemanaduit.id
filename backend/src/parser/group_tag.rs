//! `#grup` tags: `bakso 20rb #keluarga` records into the "Keluarga" group without
//! switching the active group.

/// A tag found in a message and the message with the tag removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tagged {
    /// Lowercased tag without `#`.
    pub tag: String,
    pub rest: String,
}

/// Finds the first `#word` (starting with a letter) and removes it from the text.
pub fn extract(text: &str) -> Option<Tagged> {
    let mut found: Option<String> = None;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            let words: Vec<&str> = line
                .split_whitespace()
                .filter(|w| {
                    if found.is_some() {
                        return true;
                    }
                    match tag_of(w) {
                        Some(t) => {
                            found = Some(t);
                            false
                        }
                        None => true,
                    }
                })
                .collect();
            words.join(" ")
        })
        .collect();
    let tag = found?;
    Some(Tagged {
        tag,
        rest: lines.join("\n").trim().to_string(),
    })
}

fn tag_of(word: &str) -> Option<String> {
    let body = word.strip_prefix('#')?;
    let body = body.trim_end_matches([',', '.', '!', '?', ';', ':']);
    let first = body.chars().next()?;
    if !first.is_alphabetic() {
        return None;
    }
    body.chars()
        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        .then(|| body.to_lowercase())
}

/// Group name squashed for matching: lowercase letters and digits only.
pub fn squash(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Tags that always mean the personal group.
const PERSONAL: &[&str] = &["personal", "pribadi", "sendiri", "me", "saya", "aku"];

/// Picks the group a tag refers to: an exact name, then a unique name prefix.
/// `groups` is `(id, name, is_personal)`. `Err(true)` = ambiguous, `Err(false)` = none.
pub fn resolve(tag: &str, groups: &[(i64, String, bool)]) -> Result<i64, bool> {
    let t = squash(tag);
    if t.is_empty() {
        return Err(false);
    }
    if let Some(g) = groups.iter().find(|g| squash(&g.1) == t) {
        return Ok(g.0);
    }
    if PERSONAL.contains(&t.as_str()) {
        if let Some(g) = groups.iter().find(|g| g.2) {
            return Ok(g.0);
        }
    }
    let hits: Vec<_> = groups
        .iter()
        .filter(|g| squash(&g.1).starts_with(&t) || squash(&g.1).contains(&t))
        .collect();
    match hits.as_slice() {
        [g] => Ok(g.0),
        [] => Err(false),
        _ => Err(true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_first_tag() {
        let t = extract("bakso 20rb #Keluarga").unwrap();
        assert_eq!(t.tag, "keluarga");
        assert_eq!(t.rest, "bakso 20rb");
        let t = extract("#rumah\nsabun 10rb\nberas 60rb").unwrap();
        assert_eq!(t.tag, "rumah");
        assert_eq!(t.rest, "sabun 10rb\nberas 60rb");
        let t = extract("/saldo #kantor, ").unwrap();
        assert_eq!((t.tag.as_str(), t.rest.as_str()), ("kantor", "/saldo"));
        assert_eq!(extract("bakso 20rb"), None);
        assert_eq!(extract("nomor #12 20rb"), None);
        assert_eq!(extract("bayar # 20rb"), None);
    }

    #[test]
    fn resolves_groups() {
        let g = vec![
            (1, "Personal".to_string(), true),
            (2, "Keluarga Dys".to_string(), false),
            (3, "Kantor".to_string(), false),
            (4, "Kantor Cabang".to_string(), false),
        ];
        assert_eq!(resolve("keluarga", &g), Ok(2));
        assert_eq!(resolve("keluargadys", &g), Ok(2));
        assert_eq!(resolve("pribadi", &g), Ok(1));
        assert_eq!(resolve("kantor", &g), Ok(3));
        assert_eq!(resolve("cabang", &g), Ok(4));
        assert_eq!(resolve("kan", &g), Err(true));
        assert_eq!(resolve("arisan", &g), Err(false));
    }
}
