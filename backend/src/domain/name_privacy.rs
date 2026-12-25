//! Account names are stored masked: "Dystian En" → "Dy*** E***". The full name
//! from Telegram or Google is never written anywhere, so not even someone
//! holding the database and the encryption keys can read it.

use sqlx::PgPool;

use crate::{crypto::Crypto, domain::users::decrypt_err, error::AppResult};

/// Keeps the first letter (two for words of 4+ letters) of each word.
/// Idempotent: words that already contain `*` are left as they are.
pub fn mask_name(name: &str) -> String {
    let masked: Vec<String> = name
        .split_whitespace()
        .map(|w| {
            let n = w.chars().count();
            if w.contains('*') || n <= 1 {
                return w.to_string();
            }
            let keep = if n <= 3 { 1 } else { 2 };
            format!("{}***", w.chars().take(keep).collect::<String>())
        })
        .collect();
    masked.join(" ")
}

/// "dystian@gmail.com" → "dy***@gmail.com". Idempotent.
pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((local, domain)) if !local.contains('*') => {
            let keep = if local.chars().count() <= 3 { 1 } else { 2 };
            format!(
                "{}***@{domain}",
                local.chars().take(keep).collect::<String>()
            )
        }
        _ => email.to_string(),
    }
}

/// Startup pass for accounts made before masking: masks names the user did
/// not type themselves and every stored Google email. Returns rows changed.
pub async fn run(pool: &PgPool, crypto: &Crypto) -> AppResult<u64> {
    type Row = (i64, Vec<u8>, bool, Option<Vec<u8>>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT id, display_name_enc, display_name_custom, google_email_enc FROM users",
    )
    .fetch_all(pool)
    .await?;
    let mut changed = 0;
    for (id, name_enc, custom, email_enc) in rows {
        let name = crypto.decrypt(&name_enc).map_err(decrypt_err)?;
        let email = crypto
            .decrypt_opt(email_enc.as_deref())
            .map_err(decrypt_err)?;
        let new_name = if custom {
            name.clone()
        } else {
            mask_name(&name)
        };
        let new_email = email.as_deref().map(mask_email);
        if new_name == name && new_email == email {
            continue;
        }
        sqlx::query("UPDATE users SET display_name_enc = $2, google_email_enc = $3 WHERE id = $1")
            .bind(id)
            .bind(crypto.encrypt(&new_name))
            .bind(new_email.as_deref().map(|e| crypto.encrypt(e)))
            .execute(pool)
            .await?;
        changed += 1;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_each_word_and_is_idempotent() {
        assert_eq!(mask_name("Dystian En"), "Dy*** E***");
        assert_eq!(mask_name("MEIDIANA ANINDYTA SA"), "ME*** AN*** S***");
        assert_eq!(mask_name("Ani"), "A***");
        assert_eq!(mask_name("J"), "J");
        assert_eq!(mask_name("  Budi   Santoso "), "Bu*** Sa***");
        for s in ["Dystian En", "Ani", "Budi Santoso"] {
            assert_eq!(mask_name(&mask_name(s)), mask_name(s));
        }
        assert_eq!(mask_email("dystian@gmail.com"), "dy***@gmail.com");
        assert_eq!(mask_email("ab@x.id"), "a***@x.id");
        assert_eq!(
            mask_email(&mask_email("dystian@gmail.com")),
            "dy***@gmail.com"
        );
    }
}
