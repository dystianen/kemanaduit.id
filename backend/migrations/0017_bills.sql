-- Bills and installments.
-- installments: total number of payments (NULL = open-ended); the schedule
-- ends by itself once installments_before + recorded payments reach it.
-- announced_for: due date already announced on Telegram. Manual items now
-- stay on that due date until they are paid or skipped.
ALTER TABLE recurring
  ADD COLUMN installments INT CHECK (installments BETWEEN 1 AND 600),
  ADD COLUMN installments_before INT NOT NULL DEFAULT 0
    CHECK (installments_before BETWEEN 0 AND 599),
  ADD COLUMN announced_for DATE;
