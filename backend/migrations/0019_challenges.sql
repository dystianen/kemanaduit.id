-- Weekly savings challenges: each week (Monday start, user's timezone) the user
-- picks one of three offers built from their own spending.
CREATE TABLE challenges (
  id BIGSERIAL PRIMARY KEY,
  user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  group_id BIGINT NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  week_start DATE NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('category_cap','total_cap','no_spend','save_goal','record_days')),
  category_id BIGINT REFERENCES categories(id) ON DELETE SET NULL,
  target BIGINT NOT NULL CHECK (target > 0),
  -- Average per week in the 4 weeks before (for "last weeks you spent …").
  baseline BIGINT NOT NULL DEFAULT 0,
  xp INT NOT NULL CHECK (xp > 0),
  status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','won','lost')),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  settled_at TIMESTAMPTZ,
  UNIQUE (user_id, week_start)
);
