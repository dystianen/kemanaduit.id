//! Google Gemini `generateContent` with structured JSON output.

use std::time::Duration;

use anyhow::{anyhow, Context};
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};

use super::{ReceiptDraft, ReceiptReader};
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

#[async_trait]
impl ReceiptReader for GeminiReader {
    async fn read(
        &self,
        image: &[u8],
        mime: &str,
        categories: &[String],
    ) -> anyhow::Result<ReceiptDraft> {
        let body = json!({
            "contents": [{
                "role": "user",
                "parts": [
                    {"inline_data": {"mime_type": mime, "data": STANDARD.encode(image)}},
                    {"text": prompt(categories)}
                ]
            }],
            "generationConfig": {
                "temperature": 0,
                "responseMimeType": "application/json",
                "responseSchema": schema()
            }
        });
        let resp = self
            .http
            .post(format!(
                "{}/models/{}:generateContent",
                self.base, self.model
            ))
            .header("x-goog-api-key", self.key.expose())
            .timeout(Duration::from_secs(45))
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
        parse_answer(text, categories)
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
