use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
};
use crate::domain::{categories::Category, types::TxKind};

pub fn tx_actions(tx_id: i64) -> Keyboard {
    vec![vec![
        InlineButton::Callback {
            text: "✏️ Kategori".into(),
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

pub fn dashboard_button(public_url: &str, token: &str) -> Keyboard {
    vec![vec![InlineButton::Url {
        text: "Buka Dashboard".into(),
        url: format!(
            "{}/auth/magic?token={token}",
            public_url.trim_end_matches('/')
        ),
    }]]
}
