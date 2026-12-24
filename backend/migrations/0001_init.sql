CREATE TABLE users (
  id BIGSERIAL PRIMARY KEY,
  display_name TEXT NOT NULL,
  telegram_id BIGINT UNIQUE,
  telegram_username TEXT,
  timezone TEXT NOT NULL DEFAULT 'Asia/Jakarta',
  period_start_day SMALLINT NOT NULL DEFAULT 1 CHECK (period_start_day BETWEEN 1 AND 28),
  active_group_id BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE groups (
  id BIGSERIAL PRIMARY KEY,
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  is_personal BOOLEAN NOT NULL DEFAULT false,
  owner_id BIGINT NOT NULL REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
ALTER TABLE users ADD FOREIGN KEY (active_group_id) REFERENCES groups(id) ON DELETE SET NULL;
CREATE TABLE group_members (
  group_id BIGINT REFERENCES groups(id) ON DELETE CASCADE,
  user_id BIGINT REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK (role IN ('owner','member')),
  joined_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (group_id, user_id)
);
CREATE TABLE group_invites (
  token TEXT PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  created_by BIGINT NOT NULL REFERENCES users(id),
  label TEXT,
  expires_at TIMESTAMPTZ NOT NULL,
  used_by BIGINT REFERENCES users(id),
  used_at TIMESTAMPTZ,
  revoked_at TIMESTAMPTZ
);
CREATE TABLE sessions (
  token_hash TEXT PRIMARY KEY,           -- hex(sha256(token))
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at TIMESTAMPTZ NOT NULL
);
CREATE TABLE magic_links (
  token_hash TEXT PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  expires_at TIMESTAMPTZ NOT NULL,
  used_at TIMESTAMPTZ
);
CREATE TABLE wallets (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('cash','bank','ewallet','other')),
  initial_balance BIGINT NOT NULL DEFAULT 0,
  aliases TEXT[] NOT NULL DEFAULT '{}',
  is_default BOOLEAN NOT NULL DEFAULT false
);
CREATE UNIQUE INDEX wallets_name_uq ON wallets (group_id, lower(name));
CREATE UNIQUE INDEX wallets_default_uq ON wallets (group_id) WHERE is_default;
CREATE TABLE categories (
  id BIGSERIAL PRIMARY KEY,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('income','expense')),
  icon TEXT NOT NULL DEFAULT '📦',
  color TEXT NOT NULL DEFAULT '#94a3b8',
  keywords TEXT[] NOT NULL DEFAULT '{}'
);
CREATE UNIQUE INDEX categories_name_uq ON categories (group_id, lower(name));
CREATE TABLE transactions (
  id BIGSERIAL PRIMARY KEY,
  short_id TEXT NOT NULL,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('income','expense')),
  amount BIGINT NOT NULL CHECK (amount > 0),
  category_id BIGINT REFERENCES categories(id) ON DELETE SET NULL,
  wallet_id BIGINT NOT NULL REFERENCES wallets(id),
  note TEXT NOT NULL DEFAULT '',
  occurred_on DATE NOT NULL,
  source TEXT NOT NULL CHECK (source IN ('telegram','web')),
  raw_text TEXT,
  created_by BIGINT NOT NULL REFERENCES users(id),
  updated_by BIGINT REFERENCES users(id),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (group_id, short_id)
);
CREATE INDEX transactions_list_idx ON transactions (group_id, occurred_on DESC, id DESC);
CREATE TABLE pending_prompts (
  id BIGSERIAL PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  kind TEXT NOT NULL CHECK (kind IN ('category','keyword')),
  payload JSONB NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL
);
CREATE TABLE tg_updates (update_id BIGINT PRIMARY KEY, received_at TIMESTAMPTZ NOT NULL DEFAULT now());
