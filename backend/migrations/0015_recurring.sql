-- Recurring transactions (bills, subscriptions, salary): recorded automatically
-- on their due date, or announced with a "record" button.
CREATE TABLE recurring (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('income','expense')),
  amount BIGINT NOT NULL CHECK (amount > 0),
  category_id BIGINT REFERENCES categories(id) ON DELETE SET NULL,
  -- NULL = the group's main wallet.
  wallet_id BIGINT REFERENCES wallets(id) ON DELETE SET NULL,
  note TEXT NOT NULL CHECK (length(note) BETWEEN 1 AND 200),
  frequency TEXT NOT NULL CHECK (frequency IN ('weekly','monthly','yearly')),
  -- weekly: ISO weekday 1..7; monthly/yearly: day of month 1..31 (clamped to the month's end).
  day SMALLINT NOT NULL CHECK (day BETWEEN 1 AND 31),
  -- yearly only.
  month SMALLINT CHECK (month BETWEEN 1 AND 12),
  next_on DATE NOT NULL,
  auto_record BOOLEAN NOT NULL DEFAULT TRUE,
  -- Days before next_on to send a heads-up on Telegram (0 = none).
  remind_before SMALLINT NOT NULL DEFAULT 1 CHECK (remind_before BETWEEN 0 AND 7),
  reminded_for DATE,
  active BOOLEAN NOT NULL DEFAULT TRUE,
  created_by BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CHECK ((frequency = 'yearly') = (month IS NOT NULL))
);
CREATE INDEX recurring_group_idx ON recurring (group_id, next_on);
CREATE INDEX recurring_due_idx ON recurring (next_on) WHERE active;

ALTER TABLE transactions ADD COLUMN recurring_id BIGINT REFERENCES recurring(id) ON DELETE SET NULL;
CREATE UNIQUE INDEX transactions_recurring_once
  ON transactions (recurring_id, occurred_on) WHERE recurring_id IS NOT NULL;
