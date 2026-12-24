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

#[async_trait]
pub trait ReceiptReader: Send + Sync {
    /// `categories`: expense category names of the group, to pick from.
    async fn read(
        &self,
        image: &[u8],
        mime: &str,
        categories: &[String],
    ) -> anyhow::Result<ReceiptDraft>;
}

/// Test double returning a fixed draft (or an error when `None`).
pub struct FakeReceiptReader(pub Option<ReceiptDraft>);

#[async_trait]
impl ReceiptReader for FakeReceiptReader {
    async fn read(&self, image: &[u8], _: &str, _: &[String]) -> anyhow::Result<ReceiptDraft> {
        anyhow::ensure!(!image.is_empty(), "empty image");
        self.0
            .clone()
            .ok_or_else(|| anyhow::anyhow!("fake reader failure"))
    }
}

/// Accepted upload types.
pub fn supported_mime(mime: &str) -> bool {
    matches!(
        mime,
        "image/jpeg" | "image/png" | "image/webp" | "image/heic" | "image/heif"
    )
}

/// Largest image accepted, before base64.
pub const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
