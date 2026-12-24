//! Key-check canary: proves on startup that the configured keys are the ones
//! the database was written with, so a wrong key fails fast instead of
//! creating duplicate accounts (blind index miss) or undecryptable rows.

use sqlx::PgPool;

use crate::crypto::Crypto;

const ENC_KEY: &str = "key_check_enc";
const IDX_KEY: &str = "key_check_idx";
const CANARY: &str = "northstar-key-check-v1";
pub const MISMATCH: &str = "DATA_ENCRYPTION_KEY / DATA_INDEX_KEY tidak cocok dengan database";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCheck {
    /// First start with these keys: the canary was written.
    Created,
    /// The canary matched the configured keys.
    Verified,
}

fn idx(crypto: &Crypto) -> Vec<u8> {
    crypto.blind_index("keycheck", "v1")
}

async fn read(pool: &PgPool, key: &str) -> sqlx::Result<Option<Vec<u8>>> {
    sqlx::query_scalar("SELECT value FROM app_meta WHERE key = $1")
        .bind(key)
        .fetch_optional(pool)
        .await
}

fn verify(crypto: &Crypto, enc: &[u8], index: &[u8]) -> anyhow::Result<()> {
    let enc_ok = crypto.decrypt(enc).is_ok_and(|s| s == CANARY);
    if !enc_ok || index != idx(crypto).as_slice() {
        anyhow::bail!(MISMATCH);
    }
    Ok(())
}

/// Verifies the canary, or writes it when missing. Errors with [`MISMATCH`]
/// when the keys do not match the database.
pub async fn ensure(pool: &PgPool, crypto: &Crypto) -> anyhow::Result<KeyCheck> {
    let (enc, index) = (read(pool, ENC_KEY).await?, read(pool, IDX_KEY).await?);
    if let (Some(enc), Some(index)) = (enc, index) {
        verify(crypto, &enc, &index)?;
        return Ok(KeyCheck::Verified);
    }

    // No canary yet (first start after the upgrade). If identity data was
    // already encrypted, the encryption key must be able to read it.
    let sample: Option<Vec<u8>> = sqlx::query_scalar(
        "SELECT display_name_enc FROM users WHERE display_name_enc IS NOT NULL LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    if sample.is_some_and(|s| crypto.decrypt(&s).is_err()) {
        anyhow::bail!(MISMATCH);
    }

    let mut tx = pool.begin().await?;
    for (key, value) in [(ENC_KEY, crypto.encrypt(CANARY)), (IDX_KEY, idx(crypto))] {
        sqlx::query("INSERT INTO app_meta (key, value) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(key)
            .bind(value)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    // A concurrent starter may have won the insert: verify what is stored.
    let enc = read(pool, ENC_KEY).await?.unwrap_or_default();
    let index = read(pool, IDX_KEY).await?.unwrap_or_default();
    verify(crypto, &enc, &index)?;
    Ok(KeyCheck::Created)
}
