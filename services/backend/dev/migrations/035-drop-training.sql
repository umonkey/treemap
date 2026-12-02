-- Remove the training table (#330).
-- The species quiz moved to services/learn and its progress is stored in the
-- browser, so nothing reads or writes this table anymore.

BEGIN;

DROP INDEX IF EXISTS IDX_training_user_id;
DROP INDEX IF EXISTS IDX_training_added_at;
DROP TABLE IF EXISTS training;

COMMIT;
