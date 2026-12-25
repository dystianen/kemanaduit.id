-- Names from Telegram/Google are kept only in masked form ("Dy*** E***"),
-- so nobody with the database and the keys can read them. A name the user
-- types in Settings is their own choice and marked custom.
ALTER TABLE users ADD COLUMN display_name_custom BOOLEAN NOT NULL DEFAULT false;
-- Telegram usernames are no longer kept at all.
UPDATE users SET telegram_username_enc = NULL;
