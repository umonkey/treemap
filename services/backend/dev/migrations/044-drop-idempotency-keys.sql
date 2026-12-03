-- Remove the tree creation idempotency store added for the OSM sync contract.
-- The backend no longer reads Idempotency-Key; replays are not deduplicated.
BEGIN;

DROP TABLE IF EXISTS `idempotency_keys`;

COMMIT;
