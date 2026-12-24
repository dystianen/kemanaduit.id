use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::{Rng, RngExt};
use sha2::{Digest, Sha256};

/// Formats rupiah with dot separators: `Rp18.000`, `Rp0`, `-Rp5.000`.
pub fn format_rupiah(v: i64) -> String {
    let digits = v.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if v < 0 { "-" } else { "" };
    format!("{sign}Rp{grouped}")
}

/// 32 random bytes from the CSPRNG, base64url without padding.
pub fn random_token() -> String {
    let mut buf = [0u8; 32];
    rand::rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(buf)
}

pub fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// 5 characters from `[a-z0-9]`.
pub fn new_short_id() -> String {
    const ALPHABET: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..5)
        .map(|_| ALPHABET[rng.random_range(0..ALPHABET.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rupiah() {
        assert_eq!(format_rupiah(18000), "Rp18.000");
        assert_eq!(format_rupiah(0), "Rp0");
        assert_eq!(format_rupiah(-5000), "-Rp5.000");
        assert_eq!(format_rupiah(1500000), "Rp1.500.000");
        assert_eq!(format_rupiah(999), "Rp999");
        assert_eq!(format_rupiah(i64::MIN), "-Rp9.223.372.036.854.775.808");
    }

    #[test]
    fn short_id_shape() {
        let re = regex::Regex::new("^[a-z0-9]{5}$").unwrap();
        for _ in 0..100 {
            let id = new_short_id();
            assert!(re.is_match(&id), "bad id {id}");
        }
    }

    #[test]
    fn token_shape() {
        let t = random_token();
        assert_eq!(t.len(), 43);
        assert!(t
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert_ne!(t, random_token());
    }

    #[test]
    fn sha256_known() {
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
