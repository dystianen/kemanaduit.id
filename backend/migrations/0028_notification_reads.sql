-- Which in-app notifications (the header bell) a user has already seen. The notifications
-- themselves are computed from live data; `key` names one occurrence, e.g. "debt:7:2026-12-30".
CREATE TABLE notification_reads (
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    key TEXT NOT NULL,
    read_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, key)
);
