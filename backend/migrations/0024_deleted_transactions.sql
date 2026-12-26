-- Deleted transactions are archived here for 30 days: who deleted them, how, and the full row,
-- so a mistaken delete can be undone (web "Undo") and every delete leaves a trace.
CREATE TABLE deleted_transactions (
  id          BIGINT PRIMARY KEY,
  group_id    BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  row_data    JSONB NOT NULL,
  deleted_by  BIGINT REFERENCES users(id) ON DELETE SET NULL,
  via         TEXT NOT NULL,
  deleted_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX deleted_transactions_group_idx ON deleted_transactions (group_id, deleted_at DESC);
CREATE INDEX deleted_transactions_deleted_at_idx ON deleted_transactions (deleted_at);
CREATE INDEX deleted_transactions_deleted_by_idx ON deleted_transactions (deleted_by)
  WHERE deleted_by IS NOT NULL;
