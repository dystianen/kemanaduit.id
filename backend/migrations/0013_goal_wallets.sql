-- A goal can live in a wallet:
--   earmark   = money stays in an everyday wallet, set aside for the goal
--               (saved = sum of the goal's entries, shown as "reserved" on the wallet);
--   dedicated = a wallet only for this goal (saved = that wallet's balance;
--               deposits and withdrawals are transfers from/to other wallets).
ALTER TABLE goals
  ADD COLUMN wallet_id BIGINT REFERENCES wallets(id),
  ADD COLUMN wallet_mode TEXT CHECK (wallet_mode IN ('earmark','dedicated')),
  ADD CONSTRAINT goals_wallet_mode_ck CHECK ((wallet_id IS NULL) = (wallet_mode IS NULL));
CREATE UNIQUE INDEX goals_dedicated_wallet_uq ON goals (wallet_id) WHERE wallet_mode = 'dedicated';
CREATE INDEX goals_wallet_idx ON goals (wallet_id);

-- Deposits to a dedicated goal are transfers; deleting the transfer removes the entry.
ALTER TABLE goal_entries
  ADD COLUMN transfer_id BIGINT REFERENCES transfers(id) ON DELETE CASCADE;
