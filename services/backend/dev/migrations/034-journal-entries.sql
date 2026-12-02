BEGIN;

-- Append-only history of changes to tree entities. New tree property changes
-- are written here instead of `trees_props`, which stays readable for legacy
-- data. Triggers reject every update and delete, so the table is append-only.
CREATE TABLE IF NOT EXISTS `journal_entries` (
    `id` INT NOT NULL,
    `entity_kind` TEXT NOT NULL,
    `entity_id` TEXT NOT NULL,
    `action` TEXT NOT NULL,
    `occurred_at` INT NOT NULL,
    `actor_id` INT NOT NULL,
    `source` TEXT NOT NULL,
    `correlation_id` TEXT NULL,
    `changes` TEXT NOT NULL,
    PRIMARY KEY(`id`)
);

CREATE INDEX IF NOT EXISTS `journal_entries_entity`
    ON `journal_entries` (`entity_kind`, `entity_id`, `occurred_at`, `id`);
CREATE INDEX IF NOT EXISTS `journal_entries_occurred_at`
    ON `journal_entries` (`occurred_at`, `id`);
CREATE INDEX IF NOT EXISTS `journal_entries_actor`
    ON `journal_entries` (`actor_id`, `occurred_at`);
CREATE INDEX IF NOT EXISTS `journal_entries_correlation`
    ON `journal_entries` (`correlation_id`);

CREATE TRIGGER IF NOT EXISTS `journal_entries_no_update`
BEFORE UPDATE ON `journal_entries`
BEGIN
    SELECT RAISE(ABORT, 'journal_entries is append-only');
END;

CREATE TRIGGER IF NOT EXISTS `journal_entries_no_delete`
BEFORE DELETE ON `journal_entries`
BEGIN
    SELECT RAISE(ABORT, 'journal_entries is append-only');
END;

COMMIT;
