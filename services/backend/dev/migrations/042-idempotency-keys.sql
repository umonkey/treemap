-- Stored responses for retried writes carrying an `Idempotency-Key` header
-- (#329). The record is written in the same transaction as the write it
-- covers, so a created tree and its replay response cannot diverge.
BEGIN;

CREATE TABLE IF NOT EXISTS `idempotency_keys` (
    `user_id` INT NOT NULL,
    `key` TEXT NOT NULL,
    `request_hash` TEXT NOT NULL,
    `response_status` INT NOT NULL,
    `response_body` TEXT NOT NULL,
    `created_at` INT NOT NULL,
    PRIMARY KEY(`user_id`, `key`)
);

CREATE INDEX IF NOT EXISTS `idempotency_keys_created_at` ON `idempotency_keys` (`created_at`);

COMMIT;
