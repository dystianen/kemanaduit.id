//! Applies a `#grup` tag to one message: the message is handled as if that group
//! were active, without changing the user's active group. A lone tag switches it.

use super::record::app_err;
use crate::{
    domain::{groups, users::User},
    i18n::{bot, tags},
    parser::group_tag::{extract, resolve},
    state::AppState,
};

/// `Ok(None)` when the message was fully handled (bad tag, or a lone tag that
/// switched the group); otherwise the user to act as and the text without the tag.
pub async fn apply(
    state: &AppState,
    mut user: User,
    chat_id: i64,
    text: &str,
) -> anyhow::Result<Option<(User, String)>> {
    let Some(tagged) = extract(text) else {
        return Ok(Some((user, text.to_string())));
    };
    let all = groups::list_for_user(&state.pool, user.id)
        .await
        .map_err(app_err)?;
    let refs: Vec<_> = all
        .iter()
        .map(|g| (g.id, g.name.clone(), g.is_personal))
        .collect();
    let names: Vec<String> = all.iter().map(|g| g.name.clone()).collect();
    let gid = match resolve(&tagged.tag, &refs) {
        Ok(id) => id,
        Err(ambiguous) => {
            let msg = if ambiguous {
                tags::ambiguous(user.language, &tagged.tag, &names)
            } else {
                tags::unknown(user.language, &tagged.tag, &names)
            };
            state.bot.send_message(chat_id, &msg, None).await?;
            return Ok(None);
        }
    };
    if tagged.rest.is_empty() {
        crate::domain::users::set_active_group(&state.pool, user.id, gid)
            .await
            .map_err(app_err)?;
        let name = all.iter().find(|g| g.id == gid).map(|g| g.name.as_str());
        let msg = bot::group_switched(user.language, name.unwrap_or_default());
        state.bot.send_message(chat_id, &msg, None).await?;
        return Ok(None);
    }
    user.active_group_id = gid;
    Ok(Some((user, tagged.rest)))
}
