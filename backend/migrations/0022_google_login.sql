-- Google sign-in. Like the Telegram id, the Google account id (`sub`) is
-- stored only as a blind index (for lookup) and the email encrypted.
ALTER TABLE users
  ADD COLUMN google_sub_idx BYTEA UNIQUE,
  ADD COLUMN google_email_enc BYTEA;

-- One-time codes that connect a Telegram account to a signed-in web account:
-- the web makes one, the user opens t.me/<bot>?start=link_<code>.
CREATE TABLE telegram_links (
  token_hash TEXT PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at TIMESTAMPTZ NOT NULL,
  used_at TIMESTAMPTZ
);
CREATE INDEX telegram_links_user_idx ON telegram_links (user_id);
CREATE INDEX telegram_links_expires_idx ON telegram_links (expires_at);
