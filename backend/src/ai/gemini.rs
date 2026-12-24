//! Google Gemini `generateContent` with structured JSON output.

use std::time::Duration;

use anyhow::{anyhow, Context};
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};

use super::{ReceiptDraft, ReceiptReader, StatementRow};
use crate::config::ApiKey;

const BASE: &str = "https://generativelanguage.googleapis.com/v1beta";

pub struct GeminiReader {
    http: reqwest::Client,
    key: ApiKey,
    model: String,
    base: String,
}

impl GeminiReader {
    pub fn new(key: ApiKey, model: &str) -> Self {
        Self::with_base_url(key, model, BASE)
    }

    pub fn with_base_url(key: ApiKey, model: &str, base: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            key,
            model: model.to_string(),
            base: base.trim_end_matches('/').to_string(),
        }
    }
}

fn prompt(categories: &[String]) -> String {
    format!(
        "You read Indonesian shopping receipts, invoices, and payment screenshots \
(e-wallet / m-banking / QRIS proofs).\n\
Return JSON only.\n\
- is_receipt: false if the image is not a receipt, invoice or payment proof.\n\
- merchant: the shop or payee name, short (max 40 chars), as printed. null if unknown.\n\
- total: the GRAND TOTAL actually paid, in rupiah, as an integer without separators \
(after discounts, tax and service; not the subtotal, not the cash tendered, not the change). \
Indonesian receipts use '.' as the thousands separator: 'Rp 25.500' is 25500. null if not readable.\n\
- date: transaction date as YYYY-MM-DD, null if not printed.\n\
- category: the best match from this list, copied exactly, or null if none fits: {}",
        serde_json::to_string(categories).unwrap_or_else(|_| "[]".into())
    )
}

fn schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "is_receipt": {"type": "BOOLEAN"},
            "merchant": {"type": "STRING", "nullable": true},
            "total": {"type": "INTEGER", "nullable": true},
            "date": {"type": "STRING", "nullable": true},
            "category": {"type": "STRING", "nullable": true}
        },
        "required": ["is_receipt", "merchant", "total", "date", "category"]
    })
}

#[derive(Deserialize)]
struct Raw {
    is_receipt: bool,
    merchant: Option<String>,
    total: Option<Value>,
    date: Option<String>,
    category: Option<String>,
}

/// Turns the model's JSON text into a draft, dropping implausible values.
pub fn parse_answer(text: &str, categories: &[String]) -> anyhow::Result<ReceiptDraft> {
    let raw: Raw =
        serde_json::from_str(text.trim()).context("gemini answer is not the JSON asked for")?;
    let total = raw.total.and_then(|v| match v {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .ok(),
        _ => None,
    });
    let total = total.filter(|t| *t > 0 && *t <= crate::domain::transactions::MAX_AMOUNT);
    let merchant = raw
        .merchant
        .map(|m| m.trim().chars().take(60).collect::<String>())
        .filter(|m| !m.is_empty());
    let date = raw
        .date
        .and_then(|d| NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d").ok());
    // Only names that were offered (case-insensitive), in their original spelling.
    let category = raw.category.and_then(|c| {
        categories
            .iter()
            .find(|n| n.to_lowercase() == c.trim().to_lowercase())
            .cloned()
    });
    Ok(ReceiptDraft {
        is_receipt: raw.is_receipt,
        merchant,
        total,
        date,
        category,
    })
}

fn statement_prompt(today: NaiveDate) -> String {
    format!(
        "You read Indonesian bank statements (rekening koran / mutasi rekening), credit card \
statements and e-wallet transaction histories (PDF or screenshots).\n\
Return JSON only: every transaction row, in the order printed.\n\
- date: YYYY-MM-DD. If rows print no year, use the statement period's year; if there is none, \
the most recent date not after {today}.\n\
- description: the row's description/remark, as printed, max 120 chars.\n\
- amount: rupiah as a positive integer without separators. Indonesian documents use '.' for \
thousands ('Rp 25.500' is 25500); English-style statements use ',' ('25,500.00' is 25500).\n\
- direction: 'out' for money leaving the account (debit, DB, '-', pembayaran, transfer keluar, \
tarik tunai), 'in' for money coming in (credit, CR, '+', transfer masuk, gaji, refund).\n\
Skip opening/closing balance, totals, interest summaries and header rows. \
Return an empty list if the file is not a statement or history."
    )
}

fn statement_schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "rows": {
                "type": "ARRAY",
                "items": {
                    "type": "OBJECT",
                    "properties": {
                        "date": {"type": "STRING"},
                        "description": {"type": "STRING"},
                        "amount": {"type": "INTEGER"},
                        "direction": {"type": "STRING", "enum": ["in", "out"]}
                    },
                    "required": ["date", "description", "amount", "direction"]
                }
            }
        },
        "required": ["rows"]
    })
}

#[derive(Deserialize)]
struct RawStatement {
    rows: Vec<RawRow>,
}

#[derive(Deserialize)]
struct RawRow {
    date: String,
    description: String,
    amount: Value,
    direction: String,
}

/// Turns the model's statement JSON into rows, dropping unreadable ones.
pub fn parse_statement(text: &str) -> anyhow::Result<Vec<StatementRow>> {
    let raw: RawStatement =
        serde_json::from_str(text.trim()).context("gemini answer is not the JSON asked for")?;
    Ok(raw
        .rows
        .into_iter()
        .filter_map(|r| {
            let date = NaiveDate::parse_from_str(r.date.trim(), "%Y-%m-%d").ok()?;
            let amount = match r.amount {
                Value::Number(n) => n.as_i64(),
                Value::String(s) => s
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>()
                    .parse()
                    .ok(),
                _ => None,
            }?
            .abs();
            if amount == 0 || amount > crate::domain::transactions::MAX_AMOUNT {
                return None;
            }
            let description: String = r.description.trim().chars().take(200).collect();
            let signed = if r.direction.trim().eq_ignore_ascii_case("in") {
                amount
            } else {
                -amount
            };
            Some(StatementRow {
                date,
                description,
                amount: signed,
            })
        })
        .collect())
}

impl GeminiReader {
    /// One `generateContent` call; returns the answer text.
    async fn generate(
        &self,
        file: &[u8],
        mime: &str,
        prompt: String,
        schema: Value,
        timeout: Duration,
    ) -> anyhow::Result<String> {
        let body = json!({
            "contents": [{
                "role": "user",
                "parts": [
                    {"inline_data": {"mime_type": mime, "data": STANDARD.encode(file)}},
                    {"text": prompt}
                ]
            }],
            "generationConfig": {
                "temperature": 0,
                "responseMimeType": "application/json",
                "responseSchema": schema
            }
        });
        let resp = self
            .http
            .post(format!(
                "{}/models/{}:generateContent",
                self.base, self.model
            ))
            .header("x-goog-api-key", self.key.expose())
            .timeout(timeout)
            .json(&body)
            .send()
            .await
            .map_err(reqwest::Error::without_url)
            .context("gemini request")?;
        let status = resp.status();
        let value: Value = resp
            .json()
            .await
            .map_err(reqwest::Error::without_url)
            .context("gemini response body")?;
        if !status.is_success() {
            let msg = value
                .pointer("/error/message")
                .and_then(Value::as_str)
                .unwrap_or("unknown error");
            return Err(anyhow!("gemini {status}: {msg}"));
        }
        let text = value
            .pointer("/candidates/0/content/parts/0/text")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("gemini returned no text"))?;
        Ok(text.to_string())
    }
}

#[async_trait]
impl ReceiptReader for GeminiReader {
    async fn read(
        &self,
        image: &[u8],
        mime: &str,
        categories: &[String],
    ) -> anyhow::Result<ReceiptDraft> {
        let text = self
            .generate(
                image,
                mime,
                prompt(categories),
                schema(),
                Duration::from_secs(45),
            )
            .await?;
        parse_answer(&text, categories)
    }

    async fn read_statement(
        &self,
        file: &[u8],
        mime: &str,
        today: NaiveDate,
    ) -> anyhow::Result<Vec<StatementRow>> {
        let text = self
            .generate(
                file,
                mime,
                statement_prompt(today),
                statement_schema(),
                Duration::from_secs(120),
            )
            .await?;
        parse_statement(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cats() -> Vec<String> {
        vec!["Makanan & Minuman".into(), "Belanja".into()]
    }

    #[test]
    fn parses_and_cleans() {
        let d = parse_answer(
            r#"{"is_receipt":true,"merchant":" Indomaret ","total":"Rp 25.500","date":"2026-12-24","category":"belanja"}"#,
            &cats(),
        )
        .unwrap();
        assert_eq!(d.merchant.as_deref(), Some("Indomaret"));
        assert_eq!(d.total, Some(25_500));
        assert_eq!(d.date, NaiveDate::from_ymd_opt(2026, 12, 24));
        assert_eq!(d.category.as_deref(), Some("Belanja"));
    }

    #[test]
    fn drops_unknown_category_bad_date_and_zero_total() {
        let d = parse_answer(
            r#"{"is_receipt":true,"merchant":null,"total":0,"date":"24/12/2026","category":"Elektronik"}"#,
            &cats(),
        )
        .unwrap();
        assert_eq!(d.total, None);
        assert_eq!(d.date, None);
        assert_eq!(d.category, None);
        assert_eq!(d.merchant, None);
    }

    #[test]
    fn parses_statement_rows() {
        let rows = parse_statement(
            r#"{"rows":[
              {"date":"2026-12-24","description":" QRIS KOPI ","amount":25000,"direction":"out"},
              {"date":"2026-12-25","description":"GAJI","amount":"8.000.000","direction":"in"},
              {"date":"24/12","description":"x","amount":1,"direction":"out"},
              {"date":"2026-12-25","description":"zero","amount":0,"direction":"in"}
            ]}"#,
        )
        .unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].amount, -25_000);
        assert_eq!(rows[0].description, "QRIS KOPI");
        assert_eq!(rows[1].amount, 8_000_000);
    }

    #[test]
    fn rejects_non_json() {
        assert!(parse_answer("sorry", &cats()).is_err());
    }
}

/// Live check against the real API (needs `GEMINI_API_KEY` and
/// `RECEIPT_SAMPLE=<path to a jpeg>`): `cargo test live_gemini -- --ignored`.
#[cfg(test)]
mod live {
    use super::*;

    #[tokio::test]
    #[ignore = "calls the real Gemini API"]
    async fn live_gemini() {
        let key = std::env::var("GEMINI_API_KEY").expect("GEMINI_API_KEY");
        let path = std::env::var("RECEIPT_SAMPLE").expect("RECEIPT_SAMPLE");
        let model =
            std::env::var("GEMINI_MODEL").unwrap_or_else(|_| "gemini-3.5-flash-lite".into());
        let image = std::fs::read(path).expect("read sample");
        let cats: Vec<String> = ["Makanan & Minuman", "Transportasi", "Belanja", "Tagihan"]
            .map(String::from)
            .to_vec();
        let d = GeminiReader::new(ApiKey::new(key), &model)
            .read(&image, "image/jpeg", &cats)
            .await
            .expect("gemini call");
        println!("LIVE RESULT: {d:?}");
        assert!(d.is_receipt);
    }
}
