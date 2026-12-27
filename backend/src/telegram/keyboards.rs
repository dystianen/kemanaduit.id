use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
};
use crate::{
    domain::{categories::Category, types::TxKind},
    i18n::{
        bot::{self, Text},
        Lang,
    },
    parser::WalletRef,
};

pub fn tx_actions(lang: Lang, tx_id: i64) -> Keyboard {
    vec![
        vec![
            InlineButton::Callback {
                text: Text::BtnChangeCategory.get(lang).into(),
                data: Callback::TxPickCategory(tx_id).encode(),
            },
            InlineButton::Callback {
                text: Text::BtnChangeWallet.get(lang).into(),
                data: Callback::TxPickWallet(tx_id).encode(),
            },
        ],
        vec![InlineButton::Callback {
            text: Text::BtnDelete.get(lang).into(),
            data: Callback::TxDelete(tx_id).encode(),
        }],
    ]
}

/// The group's wallets except the one the transaction is in now, two per row.
pub fn wallet_picker(wallets: &[WalletRef], current: i64, tx_id: i64) -> Keyboard {
    let buttons: Vec<InlineButton> = wallets
        .iter()
        .filter(|w| w.id != current)
        .map(|w| InlineButton::Callback {
            text: format!("💼 {}", w.name),
            data: Callback::TxSetWallet(tx_id, w.id).encode(),
        })
        .collect();
    buttons.chunks(2).map(<[_]>::to_vec).collect()
}

/// Every category, two per row: those of `kind` first, then the other kind,
/// so a message the parser guessed wrong (e.g. "freelance 400k" read as an
/// expense) can still be filed as income. Picking one sets the kind too.
pub fn category_picker(
    cats: &[Category],
    kind: TxKind,
    make: impl Fn(i64) -> Callback,
) -> Keyboard {
    let ordered = cats
        .iter()
        .filter(|c| c.kind == kind)
        .chain(cats.iter().filter(|c| c.kind != kind));
    let buttons: Vec<InlineButton> = ordered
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

/// `🇮🇩 Bahasa Indonesia` / `🇬🇧 English`, one row.
pub fn language_picker() -> Keyboard {
    vec![[Lang::Id, Lang::En]
        .into_iter()
        .map(|l| InlineButton::Callback {
            text: bot::language_button(l).into(),
            data: Callback::SetLang(l).encode(),
        })
        .collect()]
}

pub fn dashboard_button(lang: Lang, url: &str) -> Keyboard {
    vec![vec![InlineButton::Url {
        text: Text::DashboardButton.get(lang).into(),
        url: url.to_string(),
    }]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_button_only_for_public_https() {
        assert!(url_button_allowed(
            "https://kemanaduit.example.com/auth/magic?token=x"
        ));
        assert!(!url_button_allowed(
            "http://localhost:5173/auth/magic?token=x"
        ));
        assert!(!url_button_allowed("https://localhost:5173/x"));
        assert!(!url_button_allowed("https://127.0.0.1/x"));
        assert!(!url_button_allowed("http://example.com/x"));
    }
}
