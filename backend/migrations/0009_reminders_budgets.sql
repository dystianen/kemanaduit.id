-- Daily reminder + weekly summary preferences (per user).
ALTER TABLE users
  ADD COLUMN reminder_enabled BOOLEAN NOT NULL DEFAULT true,
  ADD COLUMN reminder_hour SMALLINT NOT NULL DEFAULT 20 CHECK (reminder_hour BETWEEN 0 AND 23),
  ADD COLUMN weekly_summary BOOLEAN NOT NULL DEFAULT true,
  ADD COLUMN last_reminder_on DATE,
  ADD COLUMN last_weekly_on DATE;

-- Monthly budget per expense category (NULL = no budget).
ALTER TABLE categories
  ADD COLUMN monthly_budget BIGINT CHECK (monthly_budget > 0);

-- Budget alerts already sent, so each threshold fires once per period.
CREATE TABLE budget_alerts (
  category_id BIGINT NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
  period_start DATE NOT NULL,
  threshold SMALLINT NOT NULL,
  sent_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (category_id, period_start, threshold)
);
