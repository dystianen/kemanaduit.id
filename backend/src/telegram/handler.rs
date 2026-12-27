use chrono::{DateTime, Utc};

use super::{
    afford,
    callbacks::Callback,
    commands::{self, Command},
    format, group_tag, keyboards, notify, plans, queries, record,
    record::app_err,
    recurring, splits, transfers,
    types::{CallbackQuery, Message, TgUser, Update},
};
use crate::{
    domain::{
        categories, groups,
        period::{today_in, Period},
        sessions,
        transactions::{self, DeletedVia},
        types::DebtDirection,
        users::{self, Linked, TelegramIdentity},
        wallets,
    },
    error::AppError,
    i18n::{
        bot::{self, Text},
        Lang,
    },
    state::AppState,
};

fn identity(u: &TgUser) -> TelegramIdentity {
    TelegramIdentity {
        id: u.id,
        first_name: u.first_name.clone(),
        last_name: u.last_name.clone(),
        username: u.username.clone(),
        language_code: u.language_code.clone(),
    }
}

/// Language for someone without an account yet: their Telegram client language.
fn guest_lang(u: &TgUser) -> Lang {
    Lang::from_tag(u.language_code.as_deref())
}

/// Routes a de-duplicated update.
pub async fn handle_update(state: &AppState, update: Update) -> anyhow::Result<()> {
    let (chat_type, has_from) = match (&update.message, &update.callback_query) {
        (Some(m), _) => (Some(m.chat.r#type.as_str()), m.from.is_some()),
        (None, Some(cb)) => (cb.message.as_ref().map(|m| m.chat.r#type.as_str()), true),
        (None, None) => (None, false),
    };
    if !has_from || chat_type.is_some_and(|t| t != "private") {
        return Ok(());
    }
    if let Some(cb) = update.callback_query {
        return handle_callback(state, cb).await;
    }
    if let Some(msg) = update.message {
        let Some(from) = msg.from.as_ref() else {
            return Ok(());
        };
        if let Some(img) = receipt_image(&msg) {
            return handle_photo(state, from, msg.chat.id, img, msg.date).await;
        }
        let Some(text) = msg.text.as_deref() else {
            return Ok(());
        };
        return handle_message(state, from, msg.chat.id, text, msg.date).await;
    }
    Ok(())
}

/// The receipt image in a message: the largest photo size, or an image file.
fn receipt_image(msg: &Message) -> Option<record::ReceiptImage<'_>> {
    let caption = msg.caption.as_deref();
    if let Some(p) = msg.photo.as_ref().and_then(|sizes| sizes.last()) {
        return Some(record::ReceiptImage {
            file_id: &p.file_id,
            mime: "image/jpeg",
            size: p.file_size,
            caption,
        });
    }
    let d = msg.document.as_ref()?;
    let mime = d.mime_type.as_deref()?;
    crate::ai::supported_mime(mime).then_some(record::ReceiptImage {
        file_id: &d.file_id,
        mime,
        size: d.file_size,
        caption,
    })
}

async fn handle_photo(
    state: &AppState,
    from: &TgUser,
    chat_id: i64,
    img: record::ReceiptImage<'_>,
    sent_unix: i64,
) -> anyhow::Result<()> {
    let now = (state.clock)();
    let sent_at = (sent_unix > 0)
        .then(|| DateTime::<Utc>::from_timestamp(sent_unix, 0))
        .flatten()
        .unwrap_or(now);
    let Some(user) = users::find_by_telegram_id(&state.pool, &state.crypto, from.id)
        .await
        .map_err(app_err)?
    else {
        state
            .bot
            .send_message(chat_id, Text::NeedStart.get(guest_lang(from)), None)
            .await?;
        return Ok(());
    };
    let sent_on = today_in(&user.timezone, sent_at);
    let mut img = img;
    let caption;
    let user = match img.caption {
        Some(c) => match group_tag::apply(state, user, chat_id, c).await? {
            Some((u, rest)) => {
                caption = rest;
                img.caption = (!caption.is_empty()).then_some(caption.as_str());
                u
            }
            None => return Ok(()),
        },
        None => user,
    };
    record::handle_receipt(state, &user, chat_id, img, now, sent_on).await
}

async fn handle_message(
    state: &AppState,
    from: &TgUser,
    chat_id: i64,
    text: &str,
    sent_unix: i64,
) -> anyhow::Result<()> {
    let now = (state.clock)();
    // When the user sent it (Telegram `message.date`); the clock only if absent.
    let sent_at = (sent_unix > 0)
        .then(|| DateTime::<Utc>::from_timestamp(sent_unix, 0))
        .flatten()
        .unwrap_or(now);
    let command = commands::parse(text);

    if command == Some(Command::Start) {
        if let Some(code) = start_link_code(text) {
            return link_telegram(state, from, chat_id, code).await;
        }
        let (user, created) =
            users::upsert_from_telegram(&state.pool, &state.crypto, &identity(from).private())
                .await
                .map_err(app_err)?;
        let msg = if created {
            // Greet with the name Telegram just sent; only the masked one is stored.
            format::welcome_new(user.language, &from.first_name)
        } else {
            format::welcome_back(user.language, &from.first_name)
        };
        send_with_dashboard_link(state, chat_id, &msg, user.id, user.language).await?;
        return Ok(());
    }

    let Some(user) = users::find_by_telegram_id(&state.pool, &state.crypto, from.id)
        .await
        .map_err(app_err)?
    else {
        state
            .bot
            .send_message(chat_id, Text::NeedStart.get(guest_lang(from)), None)
            .await?;
        return Ok(());
    };

    // `#grup` tag: act in that group for this message only. `/hapus #KODE` and
    // `/edit #KODE` use `#` for transaction codes, so they are left alone.
    let (user, text, command) = match command {
        Some(Command::Hapus(_) | Command::Edit(..)) => (user, text.to_string(), command),
        _ => match group_tag::apply(state, user, chat_id, text).await? {
            Some((user, text)) => {
                let command = commands::parse(&text);
                (user, text, command)
            }
            None => return Ok(()),
        },
    };
    let text = text.as_str();

    if text.trim_start().starts_with('/') {
        match command {
            Some(Command::Dashboard) => {
                send_with_dashboard_link(
                    state,
                    chat_id,
                    Text::DashboardIntro.get(user.language),
                    user.id,
                    user.language,
                )
                .await?;
            }
            Some(Command::Start) => {}
            None if bot::code_command_usage(text, user.language).is_some() => {
                let usage = bot::code_command_usage(text, user.language).unwrap_or_default();
                state.bot.send_message(chat_id, usage, None).await?;
            }
            Some(Command::Help) | None => {
                state
                    .bot
                    .send_html(chat_id, Text::Help.get(user.language))
                    .await?;
            }
            Some(Command::Saldo) => queries::saldo(state, &user, chat_id).await?,
            Some(Command::Hari) => queries::summary(state, &user, chat_id, Period::Day).await?,
            Some(Command::Minggu) => queries::summary(state, &user, chat_id, Period::Week).await?,
            Some(Command::Bulan) => queries::summary(state, &user, chat_id, Period::Month).await?,
            Some(Command::Undo) => queries::undo(state, &user, chat_id).await?,
            Some(Command::Hapus(id)) => queries::hapus(state, &user, chat_id, &id).await?,
            Some(Command::Edit(id, arg)) => queries::edit(state, &user, chat_id, &id, &arg).await?,
            Some(Command::Grup) => queries::grup(state, &user, chat_id).await?,
            Some(Command::Gajian(arg)) => {
                queries::gajian(state, &user, chat_id, arg.as_deref()).await?
            }
            Some(Command::Bahasa(arg)) => {
                queries::bahasa(state, &user, chat_id, arg.as_deref()).await?
            }
            Some(Command::Budget(arg)) => {
                notify::budget_command(state, &user, chat_id, arg.as_deref()).await?
            }
            Some(Command::Pengingat(arg)) => {
                notify::reminder_command(state, &user, chat_id, arg.as_deref()).await?
            }
            Some(Command::Target(arg)) => {
                plans::target(state, &user, chat_id, arg.as_deref()).await?
            }
            Some(Command::Nabung(arg)) => {
                plans::deposit(state, &user, chat_id, arg.as_deref(), 1).await?
            }
            Some(Command::Ambil(arg)) => {
                plans::deposit(state, &user, chat_id, arg.as_deref(), -1).await?
            }
            Some(Command::Hutang(arg)) => {
                plans::debt(
                    state,
                    &user,
                    chat_id,
                    arg.as_deref(),
                    DebtDirection::Borrowed,
                )
                .await?
            }
            Some(Command::Piutang(arg)) => {
                plans::debt(state, &user, chat_id, arg.as_deref(), DebtDirection::Lent).await?
            }
            Some(Command::Bayar(arg)) => plans::pay(state, &user, chat_id, arg.as_deref()).await?,
            Some(Command::BolehBeli(arg)) => {
                let today = today_in(&user.timezone, sent_at);
                afford::command(state, &user, chat_id, arg.as_deref(), today).await?
            }
            Some(Command::Patungan(arg)) => {
                let today = today_in(&user.timezone, sent_at);
                splits::command(state, &user, chat_id, arg.as_deref(), today).await?
            }
            Some(Command::Tantangan) => {
                super::challenges::command(state, &user, chat_id, sent_at).await?;
            }
            Some(Command::Xp) => {
                let p = crate::domain::progress::get(&state.pool, &user, sent_at)
                    .await
                    .map_err(app_err)?;
                let text = crate::i18n::progress::summary(user.language, &p);
                state.bot.send_message(chat_id, &text, None).await?;
            }
            Some(Command::Insight(arg)) => {
                let today = today_in(&user.timezone, sent_at);
                notify::insight_command(state, &user, chat_id, arg.as_deref(), today).await?
            }
            Some(Command::Rutin(arg)) => {
                let today = today_in(&user.timezone, sent_at);
                recurring::command(state, &user, chat_id, arg.as_deref(), today).await?
            }
            Some(Command::Transfer(arg)) => {
                let today = today_in(&user.timezone, sent_at);
                transfers::command(state, &user, chat_id, arg.as_deref(), today).await?
            }
        }
        return Ok(());
    }

    let occurred_on = today_in(&user.timezone, sent_at);
    if afford::try_text(state, &user, chat_id, text, occurred_on).await? {
        return Ok(());
    }
    if transfers::try_text(state, &user, chat_id, text, occurred_on).await? {
        return Ok(());
    }
    if splits::try_text(state, &user, chat_id, text, occurred_on).await? {
        return Ok(());
    }
    record::handle_text(state, &user, chat_id, text, now, occurred_on).await
}

/// Sends `msg` with a one-time dashboard login link: as an inline button when the
/// dashboard has a public https URL, otherwise appended to the text (local dev).
/// `/start link_<code>`: the code a signed-in web account made to connect Telegram.
fn start_link_code(text: &str) -> Option<&str> {
    let arg = text.trim().split_once(char::is_whitespace)?.1.trim();
    arg.strip_prefix("link_").filter(|c| !c.is_empty())
}

async fn link_telegram(
    state: &AppState,
    from: &TgUser,
    chat_id: i64,
    code: &str,
) -> anyhow::Result<()> {
    let lang = guest_lang(from);
    let Some(user_id) = sessions::consume_telegram_link(&state.pool, code)
        .await
        .map_err(app_err)?
    else {
        state
            .bot
            .send_message(chat_id, bot::telegram_link_expired(lang), None)
            .await?;
        return Ok(());
    };
    match users::link_telegram(
        &state.pool,
        &state.crypto,
        user_id,
        &identity(from).private(),
    )
    .await
    {
        Ok(Linked::Done(user)) => {
            let msg = bot::telegram_linked(user.language, &user.display_name, false);
            state.bot.send_message(chat_id, &msg, None).await?;
        }
        Ok(Linked::Moved(user)) => {
            let msg = bot::telegram_linked(user.language, &user.display_name, true);
            send_with_dashboard_link(state, chat_id, &msg, user.id, user.language).await?;
        }
        Err(AppError::Validation(m)) => {
            state
                .bot
                .send_message(chat_id, &m.render(lang), None)
                .await?;
        }
        Err(e) => return Err(app_err(e)),
    }
    Ok(())
}

async fn send_with_dashboard_link(
    state: &AppState,
    chat_id: i64,
    msg: &str,
    user_id: i64,
    lang: Lang,
) -> anyhow::Result<()> {
    let token = sessions::create_magic_link(&state.pool, user_id)
        .await
        .map_err(app_err)?;
    let url = keyboards::dashboard_url(&state.config.public_url, &token);
    if keyboards::url_button_allowed(&url) {
        state
            .bot
            .send_message(chat_id, msg, Some(keyboards::dashboard_button(lang, &url)))
            .await?;
    } else {
        let text = format!("{msg}{}", format::dashboard_link_suffix(lang, &url));
        state.bot.send_message(chat_id, &text, None).await?;
    }
    Ok(())
}

async fn handle_callback(state: &AppState, cb: CallbackQuery) -> anyhow::Result<()> {
    let result = process_callback(state, &cb).await;
    // Always answer, even when processing failed, so the client spinner stops.
    match result {
        Ok(answer) => state.bot.answer_callback(&cb.id, answer.as_deref()).await?,
        Err(e) => {
            state.bot.answer_callback(&cb.id, None).await?;
            return Err(e);
        }
    }
    Ok(())
}

/// Returns the optional toast text for `answer_callback`.
async fn process_callback(state: &AppState, cb: &CallbackQuery) -> anyhow::Result<Option<String>> {
    let Some(user) = users::find_by_telegram_id(&state.pool, &state.crypto, cb.from.id)
        .await
        .map_err(app_err)?
    else {
        return Ok(Some(Text::NeedStart.get(guest_lang(&cb.from)).into()));
    };
    let lang = user.language;
    let Some(msg) = cb.message.as_ref() else {
        return Ok(Some(Text::MessageNotFound.get(lang).into()));
    };
    let (chat_id, message_id) = (msg.chat.id, msg.message_id);
    let tx_not_found = || Ok(Some(Text::TxNotFound.get(lang).to_string()));
    let Some(callback) = cb.data.as_deref().and_then(Callback::decode) else {
        return Ok(None);
    };
    match callback {
        Callback::PromptCategory(pid, cat_id) => {
            return record::handle_prompt_category(
                state,
                &user,
                (chat_id, message_id),
                pid,
                cat_id,
                (state.clock)(),
            )
            .await;
        }
        Callback::LearnKeyword(pid, yes) => {
            return record::handle_learn_keyword(
                state,
                &user,
                (chat_id, message_id),
                pid,
                yes,
                (state.clock)(),
            )
            .await;
        }
        Callback::SetGroup(gid) => {
            return queries::set_group(state, &user, (chat_id, message_id), gid).await;
        }
        Callback::SetLang(l) => {
            return queries::set_lang(state, &user, (chat_id, message_id), l).await;
        }
        Callback::RecurringRecord(id, on) => {
            return recurring::handle_record(state, &user, (chat_id, message_id), id, on).await;
        }
        Callback::ChallengePick(i) => {
            return super::challenges::handle_pick(state, &user, (chat_id, message_id), i).await;
        }
        _ => {}
    }
    let tx_id = match callback {
        Callback::TxDelete(t)
        | Callback::TxPickCategory(t)
        | Callback::TxSetCategory(t, _)
        | Callback::TxPickWallet(t)
        | Callback::TxSetWallet(t, _) => t,
        _ => return Ok(None),
    };

    // The transaction must belong to a group the user is still a member of.
    let Some(gid) = transactions::group_id_of(&state.pool, tx_id)
        .await
        .map_err(app_err)?
    else {
        return tx_not_found();
    };
    match groups::require_member(&state.pool, gid, user.id).await {
        Ok(_) => {}
        Err(AppError::NotFound) => return tx_not_found(),
        Err(e) => return Err(app_err(e)),
    }
    let tx = match transactions::get(&state.pool, &state.crypto, gid, tx_id).await {
        Ok(t) => t,
        Err(AppError::NotFound) => return tx_not_found(),
        Err(e) => return Err(app_err(e)),
    };

    match callback {
        Callback::TxDelete(_) => {
            transactions::delete(&state.pool, gid, tx_id, Some(user.id), DeletedVia::Telegram)
                .await
                .map_err(app_err)?;
            state
                .bot
                .edit_message(
                    chat_id,
                    message_id,
                    &format!(
                        "{}\n{}",
                        Text::TxDeleted.get(lang),
                        format::compact_line(lang, &tx)
                    ),
                    None,
                )
                .await?;
        }
        Callback::TxPickCategory(_) => {
            let cats = categories::list(&state.pool, gid).await.map_err(app_err)?;
            let kb =
                keyboards::category_picker(&cats, tx.kind, |c| Callback::TxSetCategory(tx_id, c));
            if kb.is_empty() {
                return Ok(Some(Text::NoCategoriesForKind.get(lang).into()));
            }
            let text = msg.text.clone().unwrap_or_else(|| {
                format::card(
                    lang,
                    format::recorded_header(lang, tx.kind),
                    None,
                    &tx,
                    today_in(&user.timezone, (state.clock)()),
                    None,
                )
            });
            state
                .bot
                .edit_message(chat_id, message_id, &text, Some(kb))
                .await?;
        }
        Callback::TxPickWallet(_) => {
            let wals = wallets::refs(&state.pool, gid).await.map_err(app_err)?;
            let kb = keyboards::wallet_picker(&wals, tx.wallet.id, tx_id);
            if kb.is_empty() {
                return Ok(Some(Text::OnlyOneWallet.get(lang).into()));
            }
            let text = msg.text.clone().unwrap_or_else(|| {
                format::card(
                    lang,
                    format::recorded_header(lang, tx.kind),
                    None,
                    &tx,
                    today_in(&user.timezone, (state.clock)()),
                    None,
                )
            });
            state
                .bot
                .edit_message(chat_id, message_id, &text, Some(kb))
                .await?;
        }
        Callback::TxSetWallet(_, wallet_id) => {
            let patch = transactions::TxPatch {
                wallet_id: Some(wallet_id),
                ..Default::default()
            };
            let updated =
                match transactions::update(&state.pool, &state.crypto, gid, tx_id, patch, user.id)
                    .await
                {
                    Ok(t) => t,
                    Err(AppError::Validation(_)) => {
                        return Ok(Some(Text::WalletUnusable.get(lang).into()))
                    }
                    Err(AppError::NotFound) => return tx_not_found(),
                    Err(e) => return Err(app_err(e)),
                };
            state
                .bot
                .edit_message(
                    chat_id,
                    message_id,
                    &format::card(
                        lang,
                        Text::WalletUpdated.get(lang),
                        None,
                        &updated,
                        today_in(&user.timezone, (state.clock)()),
                        None,
                    ),
                    Some(keyboards::tx_actions(lang, tx_id)),
                )
                .await?;
        }
        Callback::TxSetCategory(_, cat_id) => {
            // The transaction takes the category's kind (expense <-> income).
            let cat_kind = match categories::get(&state.pool, gid, cat_id).await {
                Ok(c) => c.kind,
                Err(AppError::NotFound) => {
                    return Ok(Some(Text::CategoryUnusable.get(lang).into()))
                }
                Err(e) => return Err(app_err(e)),
            };
            let patch = transactions::TxPatch {
                kind: Some(cat_kind),
                category_id: Some(Some(cat_id)),
                ..Default::default()
            };
            let updated =
                match transactions::update(&state.pool, &state.crypto, gid, tx_id, patch, user.id)
                    .await
                {
                    Ok(t) => t,
                    Err(AppError::Validation(_)) => {
                        return Ok(Some(Text::CategoryUnusable.get(lang).into()))
                    }
                    Err(AppError::NotFound) => return tx_not_found(),
                    Err(e) => return Err(app_err(e)),
                };
            state
                .bot
                .edit_message(
                    chat_id,
                    message_id,
                    &format::card(
                        lang,
                        Text::CategoryUpdated.get(lang),
                        None,
                        &updated,
                        today_in(&user.timezone, (state.clock)()),
                        None,
                    ),
                    Some(keyboards::tx_actions(lang, tx_id)),
                )
                .await?;
        }
        _ => {}
    }
    Ok(None)
}
