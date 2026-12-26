//! Indonesian/English message catalog.
//!
//! - [`Msg`]: API/domain error messages (rendered per request language).
//! - [`bot`]: Telegram bot texts.
//! - Spreadsheet export labels live in [`crate::export`], keyed by [`Lang`].
//!
//! Indonesian is the default and keeps the original wording.

pub mod afford;
pub mod bot;
pub mod challenges;
pub mod debts;
mod errors;
pub mod insights;
pub mod plans;
pub mod progress;
pub mod push;
pub mod recurring;
pub mod splits;
pub mod tags;

pub use crate::domain::types::Lang;
pub use errors::Msg;

/// Picks the preferred supported language from an `Accept-Language` header
/// (highest q-value among `id*`/`in*`/`en*` tags). `None` when nothing matches.
pub fn from_accept_language(header: &str) -> Option<Lang> {
    let mut best: Option<(f32, usize, Lang)> = None;
    for (pos, part) in header.split(',').enumerate() {
        let mut fields = part.split(';');
        let tag = fields.next().unwrap_or("").trim();
        let q = fields
            .filter_map(|f| f.trim().strip_prefix("q="))
            .find_map(|v| v.trim().parse::<f32>().ok())
            .unwrap_or(1.0);
        let Some(lang) = Lang::from_tag_strict(tag) else {
            continue;
        };
        if q <= 0.0 {
            continue;
        }
        // Higher q wins; on equal q the earlier entry wins.
        if best.is_none_or(|(bq, _, _)| q > bq) {
            best = Some((q, pos, lang));
        }
    }
    best.map(|(_, _, l)| l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_language() {
        assert_eq!(from_accept_language("en-US,en;q=0.9"), Some(Lang::En));
        assert_eq!(
            from_accept_language("id-ID,id;q=0.9,en;q=0.8"),
            Some(Lang::Id)
        );
        assert_eq!(
            from_accept_language("fr-FR,en;q=0.5,id;q=0.7"),
            Some(Lang::Id)
        );
        assert_eq!(from_accept_language("fr, de"), None);
        assert_eq!(from_accept_language("en;q=0"), None);
        assert_eq!(from_accept_language(""), None);
    }
}
