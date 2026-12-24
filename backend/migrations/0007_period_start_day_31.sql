-- Allow payday cutoff 1..31 (days beyond the month length clamp to month end).
DO $$
DECLARE c text;
BEGIN
  FOR c IN
    SELECT conname FROM pg_constraint
    WHERE conrelid = 'users'::regclass AND contype = 'c'
      AND pg_get_constraintdef(oid) ILIKE '%period_start_day%'
  LOOP
    EXECUTE format('ALTER TABLE users DROP CONSTRAINT %I', c);
  END LOOP;
END $$;

ALTER TABLE users
  ADD CONSTRAINT users_period_start_day_check CHECK (period_start_day BETWEEN 1 AND 31);
