-- Money moved between two wallets of the same group. Not income or expense:
-- only wallet balances change. An optional admin fee is a normal expense
-- transaction (fee_tx_id), so it shows up in reports and budgets.
CREATE TABLE transfers (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  from_wallet_id BIGINT NOT NULL REFERENCES wallets(id),
  to_wallet_id BIGINT NOT NULL REFERENCES wallets(id),
  amount BIGINT NOT NULL CHECK (amount > 0),
  fee_tx_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL,
  note TEXT NOT NULL DEFAULT '',
  occurred_on DATE NOT NULL,
  source TEXT NOT NULL CHECK (source IN ('telegram','web')),
  created_by BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CHECK (from_wallet_id <> to_wallet_id)
);
CREATE INDEX transfers_list_idx ON transfers (group_id, occurred_on DESC, id DESC);
CREATE INDEX transfers_from_idx ON transfers (from_wallet_id);
CREATE INDEX transfers_to_idx ON transfers (to_wallet_id);

-- Admin fees of transfers land in Bills when the group still has that category.
UPDATE categories SET keywords = array_append(keywords, 'biaya admin')
WHERE kind = 'expense' AND lower(name) IN ('tagihan', 'bills')
  AND NOT ('biaya admin' = ANY(keywords));
