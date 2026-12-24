-- Privacy: pending prompts no longer carry the original message fragment.
UPDATE pending_prompts SET payload = payload #- '{tx,raw}' WHERE payload #> '{tx,raw}' IS NOT NULL;
UPDATE pending_prompts SET payload = payload #- '{raw}' WHERE payload ? 'raw';
