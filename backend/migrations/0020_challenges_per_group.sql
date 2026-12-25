-- A challenge per user per group per week: Personal and each family group
-- have their own.
ALTER TABLE challenges DROP CONSTRAINT challenges_user_id_week_start_key;
ALTER TABLE challenges ADD CONSTRAINT challenges_user_group_week_key UNIQUE (user_id, group_id, week_start);
