-- Privacy: the original chat message is no longer stored; clear what exists.
UPDATE transactions SET raw_text = NULL WHERE raw_text IS NOT NULL;
