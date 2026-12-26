//! Web Push (browser / installed-app notifications), implemented on RustCrypto:
//! payload encryption per RFC 8291 (`aes128gcm`, RFC 8188) and VAPID auth per RFC 8292.
//! `PushSender` delivers to one subscription; the scheduler and budget alerts use it.

use std::time::Duration;

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes128Gcm, Nonce,
};
use async_trait::async_trait;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use hkdf::Hkdf;
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey},
    elliptic_curve::sec1::ToSec1Point,
    PublicKey, SecretKey,
};
use rand::RngExt;
use serde::Serialize;
use sha2::Sha256;

/// Record size written in the aes128gcm header; our payloads fit in one record.
const RECORD_SIZE: u32 = 4096;
/// How long the push service keeps an undelivered message (seconds).
const TTL_SECS: u32 = 24 * 60 * 60;
/// VAPID token lifetime; push services accept at most 24 h.
const VAPID_EXP_SECS: i64 = 12 * 60 * 60;

/// A browser subscription as stored: endpoint URL plus the keys from `PushSubscription.getKey`.
#[derive(Debug, Clone)]
pub struct Subscription {
    pub endpoint: String,
    /// Uncompressed P-256 public key (65 bytes).
    pub p256dh: Vec<u8>,
    /// Authentication secret (16 bytes).
    pub auth: Vec<u8>,
}

/// What the service worker shows. `url` is opened when the notification is tapped; a newer
/// notification with the same `tag` replaces the older one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notification {
    pub title: String,
    pub body: String,
    pub url: String,
    pub tag: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Sent,
    /// The subscription expired or was revoked (404/410): delete it.
    Gone,
}

#[async_trait]
pub trait PushSender: Send + Sync {
    async fn send(&self, sub: &Subscription, n: &Notification) -> anyhow::Result<Delivery>;
}

/// The server's VAPID key pair.
#[derive(Clone)]
pub struct VapidKeys {
    signing: SigningKey,
    /// Uncompressed public key, base64url: what browsers need as `applicationServerKey`.
    public_b64: String,
}

impl std::fmt::Debug for VapidKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VapidKeys")
            .field("public", &self.public_b64)
            .finish_non_exhaustive()
    }
}

impl VapidKeys {
    /// Parses the private key: the 32-byte scalar, base64url (see `generate`).
    pub fn from_base64url(private: &str) -> anyhow::Result<VapidKeys> {
        let bytes = B64
            .decode(private.trim().trim_end_matches('='))
            .map_err(|_| anyhow::anyhow!("VAPID_PRIVATE_KEY must be base64url"))?;
        let secret = SecretKey::from_slice(&bytes)
            .map_err(|_| anyhow::anyhow!("VAPID_PRIVATE_KEY must be a 32-byte P-256 key"))?;
        Ok(Self::from_secret(secret))
    }

    fn from_secret(secret: SecretKey) -> VapidKeys {
        let public = secret.public_key().to_sec1_point(false);
        VapidKeys {
            signing: SigningKey::from(secret),
            public_b64: B64.encode(public.as_bytes()),
        }
    }

    /// New random key pair; returns `(private, public)` as base64url.
    pub fn generate() -> (String, String) {
        let secret = random_secret();
        let private = B64.encode(secret.to_bytes());
        (private, Self::from_secret(secret).public_b64)
    }

    pub fn public_key(&self) -> &str {
        &self.public_b64
    }

    /// `Authorization` header value for a request to `endpoint`.
    pub fn authorization(&self, endpoint: &str, subject: &str, now: i64) -> anyhow::Result<String> {
        let url = reqwest::Url::parse(endpoint)?;
        let aud = url.origin().ascii_serialization();
        let header = B64.encode(br#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = B64.encode(serde_json::to_vec(&serde_json::json!({
            "aud": aud,
            "exp": now + VAPID_EXP_SECS,
            "sub": subject,
        }))?);
        let signing_input = format!("{header}.{claims}");
        let sig: Signature = self.signing.sign(signing_input.as_bytes());
        Ok(format!(
            "vapid t={signing_input}.{}, k={}",
            B64.encode(sig.to_bytes()),
            self.public_b64
        ))
    }
}

fn random_secret() -> SecretKey {
    loop {
        let bytes: [u8; 32] = rand::rng().random();
        if let Ok(k) = SecretKey::from_slice(&bytes) {
            return k;
        }
    }
}

fn hkdf_expand(salt: &[u8], ikm: &[u8], info: &[u8], out: &mut [u8]) -> anyhow::Result<()> {
    Hkdf::<Sha256>::new(Some(salt), ikm)
        .expand(info, out)
        .map_err(|_| anyhow::anyhow!("hkdf output too long"))
}

/// Encrypts `plaintext` for a subscription (RFC 8291), with a fresh sender key and salt.
pub fn encrypt(sub: &Subscription, plaintext: &[u8]) -> anyhow::Result<Vec<u8>> {
    let salt: [u8; 16] = rand::rng().random();
    encrypt_with(sub, plaintext, &random_secret(), &salt)
}

fn encrypt_with(
    sub: &Subscription,
    plaintext: &[u8],
    sender: &SecretKey,
    salt: &[u8; 16],
) -> anyhow::Result<Vec<u8>> {
    let ua_public = PublicKey::from_sec1_bytes(&sub.p256dh)
        .map_err(|_| anyhow::anyhow!("invalid p256dh key"))?;
    anyhow::ensure!(sub.auth.len() == 16, "invalid auth secret");
    let ua_bytes = ua_public.to_sec1_point(false);
    let as_bytes = sender.public_key().to_sec1_point(false);

    let shared = p256::ecdh::diffie_hellman(sender.to_nonzero_scalar(), ua_public.as_affine());

    // IKM = HKDF(auth, ecdh, "WebPush: info" || 0 || ua_public || as_public)
    let mut key_info = b"WebPush: info\0".to_vec();
    key_info.extend_from_slice(ua_bytes.as_bytes());
    key_info.extend_from_slice(as_bytes.as_bytes());
    let mut ikm = [0u8; 32];
    hkdf_expand(&sub.auth, shared.raw_secret_bytes(), &key_info, &mut ikm)?;

    let mut cek = [0u8; 16];
    hkdf_expand(salt, &ikm, b"Content-Encoding: aes128gcm\0", &mut cek)?;
    let mut nonce = [0u8; 12];
    hkdf_expand(salt, &ikm, b"Content-Encoding: nonce\0", &mut nonce)?;

    // One record: the payload followed by the last-record delimiter (no padding).
    let mut record = plaintext.to_vec();
    record.push(2);
    anyhow::ensure!(
        record.len() + 16 <= RECORD_SIZE as usize,
        "push payload too large"
    );
    let cipher = Aes128Gcm::new(&cek.into());
    let ciphertext = cipher
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: &record,
                aad: b"",
            },
        )
        .map_err(|_| anyhow::anyhow!("push encryption failed"))?;

    let key_id = as_bytes.as_bytes();
    let mut out = Vec::with_capacity(16 + 4 + 1 + key_id.len() + ciphertext.len());
    out.extend_from_slice(salt);
    out.extend_from_slice(&RECORD_SIZE.to_be_bytes());
    out.push(u8::try_from(key_id.len()).unwrap_or(65));
    out.extend_from_slice(key_id);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Sends over HTTPS to the browser vendor's push service.
pub struct HttpPushSender {
    client: reqwest::Client,
    keys: VapidKeys,
    subject: String,
}

impl HttpPushSender {
    pub fn new(keys: VapidKeys, subject: String) -> anyhow::Result<HttpPushSender> {
        Ok(HttpPushSender {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()?,
            keys,
            subject,
        })
    }
}

#[async_trait]
impl PushSender for HttpPushSender {
    async fn send(&self, sub: &Subscription, n: &Notification) -> anyhow::Result<Delivery> {
        let body = encrypt(sub, &serde_json::to_vec(n)?)?;
        let auth = self.keys.authorization(
            &sub.endpoint,
            &self.subject,
            chrono::Utc::now().timestamp(),
        )?;
        let res = self
            .client
            .post(&sub.endpoint)
            .header("Authorization", auth)
            .header("TTL", TTL_SECS.to_string())
            .header("Urgency", "normal")
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .body(body)
            .send()
            .await?;
        match res.status().as_u16() {
            200..=299 => Ok(Delivery::Sent),
            404 | 410 => Ok(Delivery::Gone),
            s => anyhow::bail!("push service answered {s}"),
        }
    }
}

/// Test double: records what would have been sent.
#[derive(Default)]
pub struct RecordingPushSender {
    pub sent: std::sync::Mutex<Vec<(String, Notification)>>,
    /// Endpoints that answer "gone".
    pub gone: std::sync::Mutex<Vec<String>>,
}

impl RecordingPushSender {
    pub fn sent(&self) -> Vec<(String, Notification)> {
        self.sent.lock().map(|v| v.clone()).unwrap_or_default()
    }
}

#[async_trait]
impl PushSender for RecordingPushSender {
    async fn send(&self, sub: &Subscription, n: &Notification) -> anyhow::Result<Delivery> {
        if self
            .gone
            .lock()
            .map(|g| g.contains(&sub.endpoint))
            .unwrap_or(false)
        {
            return Ok(Delivery::Gone);
        }
        if let Ok(mut v) = self.sent.lock() {
            v.push((sub.endpoint.clone(), n.clone()));
        }
        Ok(Delivery::Sent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::{signature::Verifier, VerifyingKey};

    /// Decrypts like a browser would, to check the sender side end to end.
    fn decrypt(ua: &SecretKey, auth: &[u8], body: &[u8]) -> Vec<u8> {
        let salt = &body[..16];
        let rs = u32::from_be_bytes(body[16..20].try_into().unwrap());
        assert_eq!(rs, RECORD_SIZE);
        let idlen = body[20] as usize;
        let as_public = PublicKey::from_sec1_bytes(&body[21..21 + idlen]).unwrap();
        let ct = &body[21 + idlen..];
        let shared = p256::ecdh::diffie_hellman(ua.to_nonzero_scalar(), as_public.as_affine());
        let mut info = b"WebPush: info\0".to_vec();
        info.extend_from_slice(ua.public_key().to_sec1_point(false).as_bytes());
        info.extend_from_slice(as_public.to_sec1_point(false).as_bytes());
        let mut ikm = [0u8; 32];
        hkdf_expand(auth, shared.raw_secret_bytes(), &info, &mut ikm).unwrap();
        let mut cek = [0u8; 16];
        hkdf_expand(salt, &ikm, b"Content-Encoding: aes128gcm\0", &mut cek).unwrap();
        let mut nonce = [0u8; 12];
        hkdf_expand(salt, &ikm, b"Content-Encoding: nonce\0", &mut nonce).unwrap();
        let mut pt = Aes128Gcm::new(&cek.into())
            .decrypt(&Nonce::from(nonce), ct)
            .unwrap();
        assert_eq!(pt.pop(), Some(2), "last-record delimiter");
        pt
    }

    #[test]
    fn payload_round_trips_through_rfc8291_encryption() {
        let ua = random_secret();
        let auth = [7u8; 16];
        let sub = Subscription {
            endpoint: "https://push.example/abc".into(),
            p256dh: ua.public_key().to_sec1_point(false).as_bytes().to_vec(),
            auth: auth.to_vec(),
        };
        let body = encrypt(&sub, br#"{"title":"hi"}"#).unwrap();
        assert_eq!(decrypt(&ua, &auth, &body), br#"{"title":"hi"}"#);
    }

    /// RFC 8291 section 5 example: fixed keys and salt give the published ciphertext.
    #[test]
    fn matches_the_rfc8291_example() {
        let ua_private = SecretKey::from_slice(
            &B64.decode("q1dXpw3UpT5VOmu_cf_v6ih07Aems3njxI-JWgLcM94")
                .unwrap(),
        )
        .unwrap();
        let sender = SecretKey::from_slice(
            &B64.decode("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw")
                .unwrap(),
        )
        .unwrap();
        let sub = Subscription {
            endpoint: "https://push.example/x".into(),
            p256dh: ua_private
                .public_key()
                .to_sec1_point(false)
                .as_bytes()
                .to_vec(),
            auth: B64.decode("BTBZMqHH6r4Tts7J_aSIgg").unwrap(),
        };
        let salt: [u8; 16] = B64
            .decode("DGv6ra1nlYgDCS1FRnbzlw")
            .unwrap()
            .try_into()
            .unwrap();
        let body = encrypt_with(
            &sub,
            b"When I grow up, I want to be a watermelon",
            &sender,
            &salt,
        )
        .unwrap();
        assert_eq!(
            B64.encode(body),
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIg\
             Dll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN"
        );
    }

    #[test]
    fn vapid_header_is_a_valid_es256_token_for_the_push_origin() {
        let (private, public) = VapidKeys::generate();
        let keys = VapidKeys::from_base64url(&private).unwrap();
        assert_eq!(keys.public_key(), public);
        let h = keys
            .authorization(
                "https://fcm.googleapis.com/fcm/send/abc",
                "mailto:a@b.c",
                1_000,
            )
            .unwrap();
        let rest = h.strip_prefix("vapid t=").unwrap();
        let (token, k) = rest.split_once(", k=").unwrap();
        assert_eq!(k, public);
        let mut parts = token.split('.');
        let (h64, c64, s64) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        );
        let claims: serde_json::Value = serde_json::from_slice(&B64.decode(c64).unwrap()).unwrap();
        assert_eq!(claims["aud"], "https://fcm.googleapis.com");
        assert_eq!(claims["exp"], 1_000 + VAPID_EXP_SECS);
        assert_eq!(claims["sub"], "mailto:a@b.c");
        let vk = VerifyingKey::from_sec1_bytes(&B64.decode(public).unwrap()).unwrap();
        let sig = Signature::from_slice(&B64.decode(s64).unwrap()).unwrap();
        vk.verify(format!("{h64}.{c64}").as_bytes(), &sig).unwrap();
    }
}

/// Push delivery as wired into the app state: the sender plus the public key browsers need.
#[derive(Clone)]
pub struct Push {
    pub sender: std::sync::Arc<dyn PushSender>,
    pub public_key: String,
}
