-- One row per receipt scan, only to rate-limit the AI calls (no image, no result).
CREATE TABLE receipt_scans (
  id BIGSERIAL PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX receipt_scans_user_idx ON receipt_scans (user_id, created_at);
