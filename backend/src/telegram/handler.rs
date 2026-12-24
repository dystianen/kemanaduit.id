use super::types::Update;
use crate::state::AppState;

/// Routes a de-duplicated update. Bot behaviour is added in Tasks 13-15.
pub async fn handle_update(_state: &AppState, update: Update) -> anyhow::Result<()> {
    let (chat_type, has_from) = match (&update.message, &update.callback_query) {
        (Some(m), _) => (Some(m.chat.r#type.as_str()), m.from.is_some()),
        (None, Some(cb)) => (cb.message.as_ref().map(|m| m.chat.r#type.as_str()), true),
        (None, None) => (None, false),
    };
    if !has_from || chat_type.is_some_and(|t| t != "private") {
        return Ok(());
    }
    Ok(())
}
