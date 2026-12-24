//! "Boleh beli nggak?" on Telegram: `/bolehbeli sepatu 800rb` and questions
//! like "boleh beli sepatu 800rb?" (which must not be recorded as an expense).

use chrono::NaiveDate;

use super::record::app_err;
use crate::{
    domain::{afford, groups, users::User},
    i18n::afford as txt,
    parser::afford::{parse_item, question_body},
    state::AppState,
};

async fn answer(
    state: &AppState,
    user: &User,
    chat_id: i64,
    body: &str,
    today: NaiveDate,
) -> anyhow::Result<()> {
    let lang = user.language;
    let gid = user.active_group_id;
    groups::require_member(&state.pool, gid, user.id)
        .await
        .map_err(app_err)?;
    let (item, amount) = parse_item(body);
    let text = match amount {
        Some(amount) => {
            let start = u32::try_from(user.period_start_day).unwrap_or(1);
            let a = afford::assess(&state.pool, gid, &item, amount, today, start)
                .await
                .map_err(app_err)?;
            txt::render(lang, &a)
        }
        None => txt::usage(lang),
    };
    state.bot.send_message(chat_id, &text, None).await?;
    Ok(())
}

/// `/bolehbeli <item> <price>`.
pub async fn command(
    state: &AppState,
    user: &User,
    chat_id: i64,
    arg: Option<&str>,
    today: NaiveDate,
) -> anyhow::Result<()> {
    answer(state, user, chat_id, arg.unwrap_or(""), today).await
}

/// Free text: answers when the message is an affordability question.
pub async fn try_text(
    state: &AppState,
    user: &User,
    chat_id: i64,
    text: &str,
    today: NaiveDate,
) -> anyhow::Result<bool> {
    let Some(body) = question_body(text) else {
        return Ok(false);
    };
    answer(state, user, chat_id, &body, today).await?;
    Ok(true)
}
