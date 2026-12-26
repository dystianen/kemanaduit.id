-- A debt and each of its payments can move money in a wallet. The link points at the
-- transaction that did it; deleting that transaction on its own just drops the link.
ALTER TABLE debts ADD COLUMN transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL;
ALTER TABLE debt_payments ADD COLUMN transaction_id BIGINT REFERENCES transactions(id) ON DELETE SET NULL;
CREATE INDEX debts_transaction_idx ON debts (transaction_id) WHERE transaction_id IS NOT NULL;
CREATE INDEX debt_payments_transaction_idx ON debt_payments (transaction_id) WHERE transaction_id IS NOT NULL;
