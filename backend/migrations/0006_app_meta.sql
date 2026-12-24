-- Small key/value store; holds the encryption key-check canary (see domain::key_check).
CREATE TABLE app_meta (
  key TEXT PRIMARY KEY,
  value BYTEA NOT NULL
);
