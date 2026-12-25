//! `/tantangan`: weekly savings challenges in the bot.

use chrono::{DateTime, Utc};

use super::{
    callbacks::Callback,
    client::{InlineButton, Keyboard},
    record::app_err,
};
use crate::{
    domain::{challenges, users::User},
    error::AppError,
    i18n::challenges as txt,
    state::AppState,
};

pub async fn command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    now: DateTime<Utc>,
) -> anyhow::Result<()> {
    let s = challenges::state(&state.pool, user, user.active_group_id, now)
        .await
        .map_err(app_err)?;
    let kb: Option<Keyboard> = (s.current.is_none() && !s.offers.is_empty()).then(|| {
        vec![(0..s.offers.len())
            .map(|i| InlineButton::Callback {
                text: txt::btn_pick(user.language, i),
                data: Callback::ChallengePick(i64::try_from(i).unwrap_or(0)).encode(),
            })
            .collect()]
    });
    state
        .bot
        .send_message(chat_id, &txt::week(user.language, &s), kb)
        .await?;
    Ok(())
}

/// Button "Pilih N": picks and replaces the offer list with the choice.
pub async fn handle_pick(
    state: &AppState,
    user: &User,
    (chat_id, message_id): (i64, i64),
    option: i64,
) -> anyhow::Result<Option<String>> {
    let option = usize::try_from(option).unwrap_or(usize::MAX);
    match challenges::pick(
        &state.pool,
        user,
        user.active_group_id,
        option,
        (state.clock)(),
    )
    .await
    {
        Ok(c) => {
            state
                .bot
                .edit_message(chat_id, message_id, &txt::picked(user.language, &c), None)
                .await?;
            Ok(None)
        }
        Err(AppError::Validation(m)) => Ok(Some(m.render(user.language))),
        Err(e) => Err(app_err(e)),
    }
}
