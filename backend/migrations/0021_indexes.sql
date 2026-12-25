-- Indexes for the hot query paths and for every foreign key that had none
-- (Postgres does not index the referencing side; without one, deleting or
-- updating the referenced row scans the whole table).

-- transactions ---------------------------------------------------------------
-- "Recorded anything today?" (reminders, streaks) and per-member challenge sums.
CREATE INDEX IF NOT EXISTS transactions_creator_day_idx ON transactions (created_by, occurred_on);
-- The member's latest transaction in a group (bot: /edit, /hapus terakhir).
CREATE INDEX IF NOT EXISTS transactions_group_creator_recent_idx
  ON transactions (group_id, created_by, created_at DESC);
-- Budgets, category filters, category challenges; also ON DELETE SET NULL.
CREATE INDEX IF NOT EXISTS transactions_category_day_idx
  ON transactions (category_id, occurred_on) WHERE category_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS transactions_updated_by_idx
  ON transactions (updated_by) WHERE updated_by IS NOT NULL;

-- membership & auth ----------------------------------------------------------
-- Groups of a user (every page load lists them).
CREATE INDEX IF NOT EXISTS group_members_user_idx ON group_members (user_id);
CREATE INDEX IF NOT EXISTS groups_owner_idx ON groups (owner_id);
CREATE INDEX IF NOT EXISTS users_active_group_idx ON users (active_group_id);
CREATE INDEX IF NOT EXISTS sessions_user_idx ON sessions (user_id);
CREATE INDEX IF NOT EXISTS sessions_expires_idx ON sessions (expires_at);
CREATE INDEX IF NOT EXISTS magic_links_user_idx ON magic_links (user_id);
CREATE INDEX IF NOT EXISTS group_invites_group_idx ON group_invites (group_id);
CREATE INDEX IF NOT EXISTS group_invites_created_by_idx ON group_invites (created_by);
CREATE INDEX IF NOT EXISTS group_invites_used_by_idx
  ON group_invites (used_by) WHERE used_by IS NOT NULL;

-- bot bookkeeping (pruned on a schedule) -------------------------------------
CREATE INDEX IF NOT EXISTS tg_updates_received_idx ON tg_updates (received_at);
CREATE INDEX IF NOT EXISTS pending_prompts_user_idx ON pending_prompts (user_id);
CREATE INDEX IF NOT EXISTS pending_prompts_group_idx ON pending_prompts (group_id);
CREATE INDEX IF NOT EXISTS pending_prompts_expires_idx ON pending_prompts (expires_at);

-- plans ----------------------------------------------------------------------
CREATE INDEX IF NOT EXISTS recurring_wallet_idx ON recurring (wallet_id);
CREATE INDEX IF NOT EXISTS recurring_category_idx
  ON recurring (category_id) WHERE category_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS recurring_created_by_idx ON recurring (created_by);
CREATE INDEX IF NOT EXISTS transfers_fee_tx_idx ON transfers (fee_tx_id) WHERE fee_tx_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS transfers_created_by_idx ON transfers (created_by);
CREATE INDEX IF NOT EXISTS goal_entries_transfer_idx
  ON goal_entries (transfer_id) WHERE transfer_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS goal_entries_created_by_idx ON goal_entries (created_by);
CREATE INDEX IF NOT EXISTS goals_created_by_idx ON goals (created_by);
CREATE INDEX IF NOT EXISTS debts_created_by_idx ON debts (created_by);
CREATE INDEX IF NOT EXISTS debt_payments_created_by_idx ON debt_payments (created_by);

-- progress -------------------------------------------------------------------
CREATE INDEX IF NOT EXISTS challenges_group_idx ON challenges (group_id);
CREATE INDEX IF NOT EXISTS challenges_category_idx
  ON challenges (category_id) WHERE category_id IS NOT NULL;
