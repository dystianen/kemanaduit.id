-- Where the daily reminder and budget alerts go when both Telegram and web push are set up:
-- 'telegram', 'push' or 'both'. Without one of them, the other is used regardless.
ALTER TABLE users ADD COLUMN notify_via TEXT NOT NULL DEFAULT 'telegram'
    CHECK (notify_via IN ('telegram', 'push', 'both'));
