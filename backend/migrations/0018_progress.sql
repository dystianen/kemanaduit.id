-- XP and streaks. Every award is one row; (user_id, kind, ref) makes each award
-- idempotent. kind = 'day' rows (0 points) mark the local days the user recorded
-- something: the streak is computed from them.
CREATE TABLE xp_events (
  id BIGSERIAL PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  ref TEXT NOT NULL,
  day DATE NOT NULL,
  points INT NOT NULL DEFAULT 0 CHECK (points >= 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (user_id, kind, ref)
);
CREATE INDEX xp_events_user_day_idx ON xp_events (user_id, day);
