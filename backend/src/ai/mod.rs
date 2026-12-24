//! Receipt reading with a vision model. The model only extracts fields; the
//! app decides what to record. Images are never stored.

pub mod gemini;

use async_trait::async_trait;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// What the model read from a receipt photo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptDraft {
    /// `false` when the photo is not a receipt / invoice / payment proof.
    pub is_receipt: bool,
    /// Shop or payee name, short.
    pub merchant: Option<String>,
    /// Grand total actually paid, in rupiah.
    pub total: Option<i64>,
    pub date: Option<NaiveDate>,
    /// One of the category names that were offered, or `None`.
    pub category: Option<String>,
}

/// One row read from a bank statement or e-wallet history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementRow {
    pub date: NaiveDate,
    pub description: String,
    /// Signed rupiah: negative = money out.
    pub amount: i64,
}

#[async_trait]
pub trait ReceiptReader: Send + Sync {
    /// `categories`: expense category names of the group, to pick from.
    async fn read(
        &self,
        image: &[u8],
        mime: &str,
        categories: &[String],
    ) -> anyhow::Result<ReceiptDraft>;

    /// Reads the transaction rows of a bank statement / mutasi (PDF or image).
    /// `today` resolves rows printed without a year.
    async fn read_statement(
        &self,
        _file: &[u8],
        _mime: &str,
        _today: NaiveDate,
    ) -> anyhow::Result<Vec<StatementRow>> {
        anyhow::bail!("statement reading is not supported by this reader")
    }
}

/// Test double returning a fixed draft (or an error when `None`); statements
/// come back as two fixed rows.
pub struct FakeReceiptReader(pub Option<ReceiptDraft>);

#[async_trait]
impl ReceiptReader for FakeReceiptReader {
    async fn read(&self, image: &[u8], _: &str, _: &[String]) -> anyhow::Result<ReceiptDraft> {
        anyhow::ensure!(!image.is_empty(), "empty image");
        self.0
            .clone()
            .ok_or_else(|| anyhow::anyhow!("fake reader failure"))
    }

    async fn read_statement(
        &self,
        file: &[u8],
        _: &str,
        today: NaiveDate,
    ) -> anyhow::Result<Vec<StatementRow>> {
        anyhow::ensure!(!file.is_empty(), "empty file");
        anyhow::ensure!(self.0.is_some(), "fake reader failure");
        Ok(vec![
            StatementRow {
                date: today,
                description: "QRIS KOPI KENANGAN".into(),
                amount: -25_000,
            },
            StatementRow {
                date: today,
                description: "TRSF CR GAJI PT MAJU".into(),
                amount: 8_000_000,
            },
        ])
    }
}

/// Accepted statement uploads (PDF or an image of the history screen).
pub fn supported_statement_mime(mime: &str) -> bool {
    mime == "application/pdf" || supported_mime(mime)
}

/// Largest statement file accepted, before base64.
pub const MAX_STATEMENT_BYTES: usize = 10 * 1024 * 1024;

/// Accepted upload types.
pub fn supported_mime(mime: &str) -> bool {
    matches!(
        mime,
        "image/jpeg" | "image/png" | "image/webp" | "image/heic" | "image/heif"
    )
}

/// Largest image accepted, before base64.
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
