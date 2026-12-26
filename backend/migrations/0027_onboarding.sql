-- When the user finished (or skipped) the first-run setup guide. Accounts that already
-- exist count as set up, so only new sign-ups see the guide.
ALTER TABLE users ADD COLUMN onboarded_at TIMESTAMPTZ;
UPDATE users SET onboarded_at = now();
