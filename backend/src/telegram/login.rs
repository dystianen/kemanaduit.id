use std::collections::BTreeMap;

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

const MAX_AGE_SECS: i64 = 86_400;
const MAX_FUTURE_SKEW_SECS: i64 = 60;

/// Verifies a Telegram Login Widget payload (all fields as strings, including `hash`).
///
/// `data_check_string` = every `key=value` except `hash`, sorted by key, joined
/// with `\n`; secret = SHA256(bot_token); the hash is compared in constant time.
/// Also requires `auth_date` to be at most 24h old (and not in the future
/// beyond a 60s clock skew).
pub fn verify_login_widget(payload: &BTreeMap<String, String>, bot_token: &str, now: i64) -> bool {
    let Some(provided) = payload.get("hash").and_then(|h| hex::decode(h).ok()) else {
        return false;
    };
    let Some(auth_date) = payload.get("auth_date").and_then(|d| d.parse::<i64>().ok()) else {
        return false;
    };
    if now.saturating_sub(auth_date) > MAX_AGE_SECS
        || auth_date.saturating_sub(now) > MAX_FUTURE_SKEW_SECS
    {
        return false;
    }

    let data_check_string = payload
        .iter()
        .filter(|(k, _)| k.as_str() != "hash")
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");
    let secret = Sha256::digest(bot_token.as_bytes());
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(&secret) else {
        return false;
    };
    mac.update(data_check_string.as_bytes());
    mac.verify_slice(&provided).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hmac::{Hmac, KeyInit, Mac};
    use sha2::{Digest, Sha256};

    const TOKEN: &str = "123:ABC";

    pub(crate) fn sign(fields: &[(&str, &str)], bot_token: &str) -> BTreeMap<String, String> {
        let mut map: BTreeMap<String, String> = fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let dcs = map
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n");
        let secret = Sha256::digest(bot_token.as_bytes());
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&secret).unwrap();
        mac.update(dcs.as_bytes());
        map.insert("hash".into(), hex::encode(mac.finalize().into_bytes()));
        map
    }

    fn payload(auth_date: i64) -> BTreeMap<String, String> {
        sign(
            &[
                ("id", "42"),
                ("first_name", "Dys"),
                ("auth_date", &auth_date.to_string()),
            ],
            TOKEN,
        )
    }

    #[test]
    fn widget_hash_valid() {
        let now = 1_800_000_000;
        let p = payload(now);
        assert!(verify_login_widget(&p, TOKEN, now));

        let mut tampered = p.clone();
        tampered.insert("first_name".into(), "Eve".into());
        assert!(!verify_login_widget(&tampered, TOKEN, now));

        assert!(!verify_login_widget(&p, "other:token", now));

        let old = payload(now - 2 * 86400);
        assert!(!verify_login_widget(&old, TOKEN, now));
    }

    #[test]
    fn widget_rejects_edges() {
        let now = 1_800_000_000;
        // exactly 24h old is still accepted, 1s more is not
        assert!(verify_login_widget(&payload(now - 86400), TOKEN, now));
        assert!(!verify_login_widget(&payload(now - 86401), TOKEN, now));
        // slightly in the future (clock skew) ok, far future rejected
        assert!(verify_login_widget(&payload(now + 60), TOKEN, now));
        assert!(!verify_login_widget(&payload(now + 61), TOKEN, now));
        // missing / malformed hash
        let mut p = payload(now);
        p.remove("hash");
        assert!(!verify_login_widget(&p, TOKEN, now));
        p.insert("hash".into(), "zz".into());
        assert!(!verify_login_widget(&p, TOKEN, now));
        // missing auth_date
        let mut p = sign(&[("id", "42"), ("first_name", "Dys")], TOKEN);
        assert!(!verify_login_widget(&p, TOKEN, now));
        p.insert("auth_date".into(), "abc".into());
        assert!(!verify_login_widget(&p, TOKEN, now));
    }
}
