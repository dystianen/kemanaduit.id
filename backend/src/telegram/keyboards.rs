use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
};
use crate::domain::{categories::Category, types::TxKind};

pub fn tx_actions(tx_id: i64) -> Keyboard {
    vec![vec![
        InlineButton::Callback {
            text: "✏️ Ganti kategori".into(),
            data: Callback::TxPickCategory(tx_id).encode(),
        },
        InlineButton::Callback {
            text: "🗑 Hapus".into(),
            data: Callback::TxDelete(tx_id).encode(),
        },
    ]]
}

pub fn category_picker(
    cats: &[Category],
    kind: TxKind,
    make: impl Fn(i64) -> Callback,
) -> Keyboard {
    let buttons: Vec<InlineButton> = cats
        .iter()
        .filter(|c| c.kind == kind)
        .map(|c| InlineButton::Callback {
            text: format!("{} {}", c.icon, c.name),
            data: make(c.id).encode(),
        })
        .collect();
    buttons.chunks(2).map(<[_]>::to_vec).collect()
}

pub fn dashboard_url(public_url: &str, token: &str) -> String {
    format!(
        "{}/auth/magic?token={token}",
        public_url.trim_end_matches('/')
    )
}

/// Telegram rejects inline URL buttons pointing at non-public hosts
/// (`localhost`, `127.0.0.1`, plain `http`), so those links go in the text.
pub fn url_button_allowed(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', ':', '?']).next().unwrap_or("");
    !(host.is_empty() || host == "localhost" || host.starts_with("127.") || host == "[::1]")
}

pub fn dashboard_button(url: &str) -> Keyboard {
    vec![vec![InlineButton::Url {
        text: "Buka dashboard".into(),
        url: url.to_string(),
    }]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_button_only_for_public_https() {
        assert!(url_button_allowed(
            "https://northstar.example.com/auth/magic?token=x"
        ));
        assert!(!url_button_allowed(
            "http://localhost:5173/auth/magic?token=x"
        ));
        assert!(!url_button_allowed("https://localhost:5173/x"));
        assert!(!url_button_allowed("https://127.0.0.1/x"));
        assert!(!url_button_allowed("http://example.com/x"));
    }
}
