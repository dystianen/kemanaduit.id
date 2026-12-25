use std::{sync::Mutex, time::Duration};

use anyhow::{anyhow, Context};
use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use super::types::Update;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineButton {
    Callback { text: String, data: String },
    Url { text: String, url: String },
}

pub type Keyboard = Vec<Vec<InlineButton>>;

#[async_trait]
pub trait BotApi: Send + Sync {
    async fn send_message(
        &self,
        chat_id: i64,
        text: &str,
        kb: Option<Keyboard>,
    ) -> anyhow::Result<i64>;
    /// Like [`send_message`](Self::send_message), with Telegram HTML markup
    /// (`<b>`, `<code>`…). Only for fixed texts: user input is not escaped.
    async fn send_html(&self, chat_id: i64, html: &str) -> anyhow::Result<i64> {
        self.send_message(chat_id, html, None).await
    }
    async fn edit_message(
        &self,
        chat_id: i64,
        message_id: i64,
        text: &str,
        kb: Option<Keyboard>,
    ) -> anyhow::Result<()>;
    async fn answer_callback(&self, callback_id: &str, text: Option<&str>) -> anyhow::Result<()>;
    /// Downloads a file the user sent (photo, document) by its `file_id`.
    async fn download_file(&self, file_id: &str) -> anyhow::Result<Vec<u8>>;
}

/// Bot implementation that does nothing; used for `TELEGRAM_MODE=off`.
pub struct NoopBotApi;

#[async_trait]
impl BotApi for NoopBotApi {
    async fn send_message(&self, _: i64, _: &str, _: Option<Keyboard>) -> anyhow::Result<i64> {
        Ok(0)
    }
    async fn edit_message(
        &self,
        _: i64,
        _: i64,
        _: &str,
        _: Option<Keyboard>,
    ) -> anyhow::Result<()> {
        Ok(())
    }
    async fn answer_callback(&self, _: &str, _: Option<&str>) -> anyhow::Result<()> {
        Ok(())
    }
    async fn download_file(&self, _: &str) -> anyhow::Result<Vec<u8>> {
        Err(anyhow!("telegram is off"))
    }
}

fn reply_markup(kb: &Keyboard) -> Value {
    let rows: Vec<Vec<Value>> = kb
        .iter()
        .map(|row| {
            row.iter()
                .map(|b| match b {
                    InlineButton::Callback { text, data } => {
                        json!({"text": text, "callback_data": data})
                    }
                    InlineButton::Url { text, url } => json!({"text": text, "url": url}),
                })
                .collect()
        })
        .collect();
    json!({ "inline_keyboard": rows })
}

pub struct HttpBotApi {
    http: reqwest::Client,
    base: String,
    /// `{server}/file/bot{token}`: where `getFile` paths are downloaded from.
    file_base: String,
}

impl HttpBotApi {
    pub fn new(token: &str) -> Self {
        Self::with_base_url(token, "https://api.telegram.org")
    }

    /// Like `new`, but against another server (tests).
    pub fn with_base_url(token: &str, base_url: &str) -> Self {
        let root = base_url.trim_end_matches('/');
        Self {
            http: reqwest::Client::new(),
            base: format!("{root}/bot{token}"),
            file_base: format!("{root}/file/bot{token}"),
        }
    }

    async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        body: Value,
        timeout: Duration,
    ) -> anyhow::Result<T> {
        let resp = self
            .http
            .post(format!("{}/{method}", self.base))
            .timeout(timeout)
            .json(&body)
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("telegram {method} request"))?;
        let value: Value = resp
            .json()
            .await
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("telegram {method} response body"))?;
        if value.get("ok").and_then(Value::as_bool) != Some(true) {
            let desc = value
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("unknown error");
            return Err(anyhow!("telegram {method} failed: {desc}"));
        }
        serde_json::from_value(value.get("result").cloned().unwrap_or(Value::Null))
            .with_context(|| format!("telegram {method} result"))
    }

    pub async fn get_updates(&self, offset: i64, timeout: u64) -> anyhow::Result<Vec<Update>> {
        self.call(
            "getUpdates",
            json!({"offset": offset, "timeout": timeout, "allowed_updates": ["message", "callback_query"]}),
            Duration::from_secs(35),
        )
        .await
    }

    pub async fn delete_webhook(&self) -> anyhow::Result<()> {
        self.call::<Value>("deleteWebhook", json!({}), Duration::from_secs(10))
            .await
            .map(|_| ())
    }
}

const SHORT: Duration = Duration::from_secs(10);

#[async_trait]
impl BotApi for HttpBotApi {
    async fn send_message(
        &self,
        chat_id: i64,
        text: &str,
        kb: Option<Keyboard>,
    ) -> anyhow::Result<i64> {
        let mut body = json!({"chat_id": chat_id, "text": text});
        if let Some(kb) = &kb {
            body["reply_markup"] = reply_markup(kb);
        }
        let sent: Value = self.call("sendMessage", body, SHORT).await?;
        sent.get("message_id")
            .and_then(Value::as_i64)
            .ok_or_else(|| anyhow!("sendMessage result has no message_id"))
    }

    async fn send_html(&self, chat_id: i64, html: &str) -> anyhow::Result<i64> {
        let body = json!({
            "chat_id": chat_id,
            "text": html,
            "parse_mode": "HTML",
            "link_preview_options": {"is_disabled": true},
        });
        let sent: Value = self.call("sendMessage", body, SHORT).await?;
        sent.get("message_id")
            .and_then(Value::as_i64)
            .ok_or_else(|| anyhow!("sendMessage result has no message_id"))
    }

    async fn edit_message(
        &self,
        chat_id: i64,
        message_id: i64,
        text: &str,
        kb: Option<Keyboard>,
    ) -> anyhow::Result<()> {
        let mut body = json!({"chat_id": chat_id, "message_id": message_id, "text": text});
        if let Some(kb) = &kb {
            body["reply_markup"] = reply_markup(kb);
        }
        self.call::<Value>("editMessageText", body, SHORT)
            .await
            .map(|_| ())
    }

    async fn answer_callback(&self, callback_id: &str, text: Option<&str>) -> anyhow::Result<()> {
        let mut body = json!({"callback_query_id": callback_id});
        if let Some(t) = text {
            body["text"] = json!(t);
        }
        self.call::<Value>("answerCallbackQuery", body, SHORT)
            .await
            .map(|_| ())
    }

    async fn download_file(&self, file_id: &str) -> anyhow::Result<Vec<u8>> {
        let file: Value = self
            .call("getFile", json!({"file_id": file_id}), SHORT)
            .await?;
        let path = file
            .get("file_path")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("getFile result has no file_path"))?;
        // The URL carries the bot token: strip it from any error.
        let resp = self
            .http
            .get(format!("{}/{path}", self.file_base))
            .timeout(Duration::from_secs(30))
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .context("telegram file download")?
            .error_for_status()
            .map_err(reqwest::Error::without_url)
            .context("telegram file download")?;
        let bytes = resp
            .bytes()
            .await
            .map_err(reqwest::Error::without_url)
            .context("telegram file body")?;
        Ok(bytes.to_vec())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentKind {
    Send,
    Edit,
    Answer,
}

#[derive(Debug, Clone)]
pub struct Sent {
    pub kind: SentKind,
    pub chat_id: i64,
    pub message_id: i64,
    pub text: String,
    pub kb: Option<Keyboard>,
}

/// Test double that records every call. `pub` so integration tests can use it.
#[derive(Default)]
pub struct RecordingBotApi {
    sent: Mutex<Vec<Sent>>,
    next_id: Mutex<i64>,
}

impl RecordingBotApi {
    /// Drains and returns everything recorded so far.
    pub fn take(&self) -> Vec<Sent> {
        std::mem::take(&mut *self.sent.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn push(&self, s: Sent) {
        self.sent.lock().unwrap_or_else(|e| e.into_inner()).push(s);
    }
}

#[async_trait]
impl BotApi for RecordingBotApi {
    async fn send_message(
        &self,
        chat_id: i64,
        text: &str,
        kb: Option<Keyboard>,
    ) -> anyhow::Result<i64> {
        let message_id = {
            let mut n = self.next_id.lock().unwrap_or_else(|e| e.into_inner());
            *n += 1;
            *n
        };
        self.push(Sent {
            kind: SentKind::Send,
            chat_id,
            message_id,
            text: text.to_string(),
            kb,
        });
        Ok(message_id)
    }

    async fn edit_message(
        &self,
        chat_id: i64,
        message_id: i64,
        text: &str,
        kb: Option<Keyboard>,
    ) -> anyhow::Result<()> {
        self.push(Sent {
            kind: SentKind::Edit,
            chat_id,
            message_id,
            text: text.to_string(),
            kb,
        });
        Ok(())
    }

    async fn answer_callback(&self, _callback_id: &str, text: Option<&str>) -> anyhow::Result<()> {
        self.push(Sent {
            kind: SentKind::Answer,
            chat_id: 0,
            message_id: 0,
            text: text.unwrap_or("").to_string(),
            kb: None,
        });
        Ok(())
    }

    /// Returns fake image bytes; a `file_id` of `"missing"` fails.
    async fn download_file(&self, file_id: &str) -> anyhow::Result<Vec<u8>> {
        anyhow::ensure!(file_id != "missing", "file not found");
        Ok(b"fake-image".to_vec())
    }
}
