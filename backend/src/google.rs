//! Google sign-in: checks the ID token ("credential") that Google Identity
//! Services hands to the browser.

use async_trait::async_trait;
use serde::Deserialize;

/// The verified Google account behind a credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    /// Stable account id.
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
}

#[async_trait]
pub trait GoogleVerifier: Send + Sync {
    /// `None` when the credential is invalid, expired, for another app, or
    /// its email is not verified.
    async fn verify(&self, credential: &str) -> Option<GoogleIdentity>;
}

/// Verifies with Google's `tokeninfo` endpoint, which checks the signature and
/// expiry; the audience, issuer and verified email are checked here.
pub struct HttpGoogleVerifier {
    http: reqwest::Client,
    client_id: String,
}

impl HttpGoogleVerifier {
    pub fn new(client_id: &str) -> HttpGoogleVerifier {
        HttpGoogleVerifier {
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
            client_id: client_id.to_string(),
        }
    }
}

#[derive(Deserialize)]
struct TokenInfo {
    aud: String,
    iss: String,
    sub: String,
    email: Option<String>,
    /// `"true"` / `"false"` (a string in tokeninfo answers).
    email_verified: Option<serde_json::Value>,
    name: Option<String>,
}

fn accept(info: TokenInfo, client_id: &str) -> Option<GoogleIdentity> {
    let verified = match info.email_verified {
        Some(serde_json::Value::Bool(b)) => b,
        Some(serde_json::Value::String(s)) => s == "true",
        _ => false,
    };
    let issuer_ok = info.iss == "accounts.google.com" || info.iss == "https://accounts.google.com";
    if info.aud != client_id || !issuer_ok || !verified || info.sub.is_empty() {
        return None;
    }
    Some(GoogleIdentity {
        sub: info.sub,
        email: info.email.filter(|e| !e.is_empty())?,
        name: info.name.filter(|n| !n.trim().is_empty()),
    })
}

#[async_trait]
impl GoogleVerifier for HttpGoogleVerifier {
    async fn verify(&self, credential: &str) -> Option<GoogleIdentity> {
        // A JWT is base64url segments joined by dots, so it is URL-safe as is.
        let jwt_chars = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
        if credential.is_empty() || credential.len() > 4096 || !credential.chars().all(jwt_chars) {
            return None;
        }
        let res = self
            .http
            .get(format!(
                "https://oauth2.googleapis.com/tokeninfo?id_token={credential}"
            ))
            .send()
            .await
            .inspect_err(|e| tracing::warn!(error = %e, "google tokeninfo request failed"))
            .ok()?;
        if !res.status().is_success() {
            return None;
        }
        accept(res.json().await.ok()?, &self.client_id)
    }
}

/// For tests: a credential `"sub|email|name"` is valid; anything else is not.
pub struct FakeGoogleVerifier;

#[async_trait]
impl GoogleVerifier for FakeGoogleVerifier {
    async fn verify(&self, credential: &str) -> Option<GoogleIdentity> {
        let mut parts = credential.splitn(3, '|');
        let sub = parts.next().filter(|s| !s.is_empty())?.to_string();
        let email = parts.next().filter(|s| s.contains('@'))?.to_string();
        let name = parts.next().map(str::to_string);
        Some(GoogleIdentity { sub, email, name })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(aud: &str, iss: &str, verified: serde_json::Value) -> TokenInfo {
        TokenInfo {
            aud: aud.into(),
            iss: iss.into(),
            sub: "123".into(),
            email: Some("a@b.c".into()),
            email_verified: Some(verified),
            name: Some("Ana".into()),
        }
    }

    #[test]
    fn checks_audience_issuer_and_verified_email() {
        let ok = info("app", "https://accounts.google.com", "true".into());
        assert_eq!(accept(ok, "app").map(|i| i.sub), Some("123".into()));
        assert!(accept(info("app", "accounts.google.com", true.into()), "app").is_some());
        assert!(accept(info("other", "accounts.google.com", true.into()), "app").is_none());
        assert!(accept(info("app", "evil.com", true.into()), "app").is_none());
        assert!(accept(info("app", "accounts.google.com", "false".into()), "app").is_none());
    }
}
