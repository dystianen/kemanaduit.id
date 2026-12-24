//! Encryption at rest for account identity (names, usernames, Telegram ids).
//!
//! Stored format (`BYTEA`): `[1-byte key version][12-byte nonce][ciphertext+tag]`,
//! AES-256-GCM with a random nonce per value. The version byte is also bound as
//! associated data. Equality lookups go through [`Crypto::blind_index`], an
//! HMAC-SHA256 under a separate key.

use std::fmt;

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use hmac::{Hmac, Mac};
use rand::Rng;
use sha2::Sha256;

const KEY_VERSION: u8 = 1;
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;
pub const KEY_LEN: usize = 32;

/// A 32-byte secret key. `Debug` never prints the bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretKey([u8; KEY_LEN]);

impl SecretKey {
    /// Parses a base64 (standard alphabet) key that must decode to exactly 32 bytes.
    /// The error message names the variable but never echoes the value.
    pub fn from_base64(name: &str, value: &str) -> anyhow::Result<SecretKey> {
        let bytes = STANDARD.decode(value.trim()).map_err(|_| {
            anyhow::anyhow!("{name} must be base64 (generate: openssl rand -base64 32)")
        })?;
        let arr: [u8; KEY_LEN] = bytes.try_into().map_err(|b: Vec<u8>| {
            anyhow::anyhow!(
                "{name} must decode to {KEY_LEN} bytes, got {} (generate: openssl rand -base64 32)",
                b.len()
            )
        })?;
        Ok(SecretKey(arr))
    }

    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> SecretKey {
        SecretKey(bytes)
    }

    /// True for the fixed test keys and any key made of one repeated byte.
    pub fn is_weak(&self) -> bool {
        self.0.iter().all(|&b| b == self.0[0])
            || *self == test_encryption_key()
            || *self == test_index_key()
    }
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey([redacted])")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoError {
    /// Shorter than version + nonce + tag.
    Truncated,
    /// Key version this build does not know (e.g. written after a rotation).
    UnknownVersion(u8),
    /// Authentication failed: wrong key or tampered data.
    Decrypt,
    /// Decrypted bytes are not UTF-8.
    Utf8,
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptoError::Truncated => f.write_str("encrypted value is truncated"),
            CryptoError::UnknownVersion(v) => write!(f, "unknown encryption key version {v}"),
            CryptoError::Decrypt => f.write_str("decryption failed (wrong key or tampered data)"),
            CryptoError::Utf8 => f.write_str("decrypted value is not UTF-8"),
        }
    }
}

impl std::error::Error for CryptoError {}

pub struct Crypto {
    cipher: Aes256Gcm,
    index_key: SecretKey,
}

impl fmt::Debug for Crypto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Crypto([redacted])")
    }
}

impl Crypto {
    pub fn new(encryption_key: &SecretKey, index_key: &SecretKey) -> Crypto {
        Crypto {
            cipher: Aes256Gcm::new(&encryption_key.0.into()),
            index_key: index_key.clone(),
        }
    }

    /// Fixed keys shared with `Config::for_tests`. Never use outside tests.
    pub fn for_tests() -> Crypto {
        Crypto::new(&test_encryption_key(), &test_index_key())
    }

    pub fn encrypt(&self, plaintext: &str) -> Vec<u8> {
        let mut nonce = [0u8; NONCE_LEN];
        rand::rng().fill_bytes(&mut nonce);
        let aad = [KEY_VERSION];
        let ct = self
            .cipher
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: plaintext.as_bytes(),
                    aad: &aad,
                },
            )
            // Only fails for inputs beyond GCM's ~64 GiB limit.
            .expect("AES-GCM encryption cannot fail for small inputs");
        let mut out = Vec::with_capacity(1 + NONCE_LEN + ct.len());
        out.push(KEY_VERSION);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        out
    }

    pub fn decrypt(&self, blob: &[u8]) -> Result<String, CryptoError> {
        let (&version, rest) = blob.split_first().ok_or(CryptoError::Truncated)?;
        if version != KEY_VERSION {
            return Err(CryptoError::UnknownVersion(version));
        }
        if rest.len() < NONCE_LEN + TAG_LEN {
            return Err(CryptoError::Truncated);
        }
        let (nonce, ct) = rest.split_at(NONCE_LEN);
        let nonce: [u8; NONCE_LEN] = nonce.try_into().map_err(|_| CryptoError::Truncated)?;
        let aad = [version];
        let pt = self
            .cipher
            .decrypt(&Nonce::from(nonce), Payload { msg: ct, aad: &aad })
            .map_err(|_| CryptoError::Decrypt)?;
        String::from_utf8(pt).map_err(|_| CryptoError::Utf8)
    }

    pub fn decrypt_opt(&self, blob: Option<&[u8]>) -> Result<Option<String>, CryptoError> {
        blob.map(|b| self.decrypt(b)).transpose()
    }

    /// Deterministic HMAC-SHA256 over `"{domain}:{value}"` with the index key,
    /// for equality lookups on encrypted columns.
    pub fn blind_index(&self, domain: &str, value: &str) -> Vec<u8> {
        let mut mac = <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(&self.index_key.0)
            .expect("HMAC accepts any key length");
        mac.update(domain.as_bytes());
        mac.update(b":");
        mac.update(value.as_bytes());
        mac.finalize().into_bytes().to_vec()
    }
}

/// Test-only encryption key (`DATA_ENCRYPTION_KEY` in CI uses the same value).
pub fn test_encryption_key() -> SecretKey {
    SecretKey([0x11; KEY_LEN])
}

/// Test-only index key (`DATA_INDEX_KEY` in CI uses the same value).
pub fn test_index_key() -> SecretKey {
    SecretKey([0x22; KEY_LEN])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crypto() -> Crypto {
        Crypto::for_tests()
    }

    #[test]
    fn round_trip() {
        let c = crypto();
        for s in ["", "Budi Santoso", "emoji 💸 ünïcödé", "123456789"] {
            let blob = c.encrypt(s);
            assert_eq!(blob[0], KEY_VERSION);
            assert_eq!(blob.len(), 1 + NONCE_LEN + s.len() + TAG_LEN);
            assert_eq!(c.decrypt(&blob).unwrap(), s);
        }
    }

    #[test]
    fn random_nonce_gives_different_ciphertexts() {
        let c = crypto();
        let a = c.encrypt("Budi");
        let b = c.encrypt("Budi");
        assert_ne!(a, b);
        assert_ne!(a[1..1 + NONCE_LEN], b[1..1 + NONCE_LEN]);
        assert!(!a.windows(4).any(|w| w == b"Budi"));
    }

    #[test]
    fn tampering_fails() {
        let c = crypto();
        let blob = c.encrypt("Budi");
        for i in 1..blob.len() {
            let mut t = blob.clone();
            t[i] ^= 0x01;
            assert_eq!(c.decrypt(&t), Err(CryptoError::Decrypt), "byte {i}");
        }
        assert_eq!(
            c.decrypt(&blob[..blob.len() - 1]),
            Err(CryptoError::Decrypt)
        );
        assert_eq!(c.decrypt(&blob[..10]), Err(CryptoError::Truncated));
        assert_eq!(c.decrypt(&[]), Err(CryptoError::Truncated));
    }

    #[test]
    fn unknown_version_is_rejected() {
        let c = crypto();
        let mut blob = c.encrypt("Budi");
        blob[0] = 2;
        assert_eq!(c.decrypt(&blob), Err(CryptoError::UnknownVersion(2)));
    }

    #[test]
    fn wrong_key_fails() {
        let blob = crypto().encrypt("Budi");
        let other = Crypto::new(&SecretKey([0x33; KEY_LEN]), &test_index_key());
        assert_eq!(other.decrypt(&blob), Err(CryptoError::Decrypt));
    }

    #[test]
    fn blind_index_properties() {
        let c = crypto();
        let a = c.blind_index("telegram_id", "920101");
        assert_eq!(a.len(), 32);
        assert_eq!(a, c.blind_index("telegram_id", "920101"));
        assert_ne!(a, c.blind_index("telegram_id", "920102"));
        assert_ne!(a, c.blind_index("other", "920101"));
        let other = Crypto::new(&test_encryption_key(), &SecretKey([0x44; KEY_LEN]));
        assert_ne!(a, other.blind_index("telegram_id", "920101"));
        // The encryption key does not influence the index.
        let same_idx = Crypto::new(&SecretKey([0x55; KEY_LEN]), &test_index_key());
        assert_eq!(a, same_idx.blind_index("telegram_id", "920101"));
    }

    #[test]
    fn key_parsing() {
        let good = STANDARD.encode([7u8; 32]);
        assert_eq!(
            SecretKey::from_base64("K", &good).unwrap(),
            SecretKey([7; 32])
        );
        let short = STANDARD.encode([7u8; 16]);
        let err = SecretKey::from_base64("K", &short).unwrap_err().to_string();
        assert!(err.contains("32 bytes") && err.contains("got 16"), "{err}");
        assert!(!err.contains(&short));
        assert!(SecretKey::from_base64("K", "not base64!!").is_err());
        assert!(SecretKey::from_base64("K", "").is_err());
    }

    #[test]
    fn debug_redacts() {
        let k = SecretKey([0xAB; KEY_LEN]);
        assert_eq!(format!("{k:?}"), "SecretKey([redacted])");
        assert_eq!(format!("{:?}", crypto()), "Crypto([redacted])");
    }
}
