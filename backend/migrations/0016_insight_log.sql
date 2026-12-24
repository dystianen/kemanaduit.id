-- Start of the monthly period whose insights were last sent on Telegram.
ALTER TABLE users ADD COLUMN last_insight_on DATE;
