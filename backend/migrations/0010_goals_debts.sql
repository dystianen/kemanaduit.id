-- Savings goals (per group) and their deposits/withdrawals.
CREATE TABLE goals (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 60),
  icon TEXT NOT NULL DEFAULT '🎯',
  target_amount BIGINT NOT NULL CHECK (target_amount > 0),
  deadline DATE,
  created_by BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX goals_name_uq ON goals (group_id, lower(name));
CREATE TABLE goal_entries (
  id BIGSERIAL PRIMARY KEY,
  goal_id BIGINT NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
  amount BIGINT NOT NULL CHECK (amount <> 0), -- negative = withdrawal
  note TEXT NOT NULL DEFAULT '',
  created_by BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX goal_entries_goal_idx ON goal_entries (goal_id, created_at DESC);

-- Debts: 'lent' = someone owes the group (piutang), 'borrowed' = the group owes (hutang).
CREATE TABLE debts (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  direction TEXT NOT NULL CHECK (direction IN ('lent','borrowed')),
  person TEXT NOT NULL CHECK (length(person) BETWEEN 1 AND 60),
  amount BIGINT NOT NULL CHECK (amount > 0),
  note TEXT NOT NULL DEFAULT '',
  due_on DATE,
  created_by BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX debts_group_idx ON debts (group_id, created_at DESC);
CREATE TABLE debt_payments (
  id BIGSERIAL PRIMARY KEY,
  debt_id BIGINT NOT NULL REFERENCES debts(id) ON DELETE CASCADE,
  amount BIGINT NOT NULL CHECK (amount > 0),
  paid_on DATE NOT NULL,
  created_by BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX debt_payments_debt_idx ON debt_payments (debt_id);
