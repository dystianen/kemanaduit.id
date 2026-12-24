-- Account identity is stored encrypted (see src/crypto.rs). The plaintext
-- columns stay for now: domain::identity_migration encrypts existing rows on
-- startup, then drops them and makes display_name_enc NOT NULL.
ALTER TABLE users
  ADD COLUMN display_name_enc BYTEA,
  ADD COLUMN telegram_username_enc BYTEA,
  ADD COLUMN telegram_id_enc BYTEA,
  ADD COLUMN telegram_id_idx BYTEA UNIQUE,
  ALTER COLUMN display_name DROP NOT NULL;

ALTER TABLE group_invites ADD COLUMN label_enc BYTEA;
