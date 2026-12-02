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

-- One row per field change, with `new` rendered as text because the history
-- API returns strings. Typed reads stay in the Rust model.
CREATE VIEW IF NOT EXISTS `journal_changes` AS
SELECT e.`id` AS `entry_id`,
       e.`entity_kind` AS `entity_kind`,
       e.`entity_id` AS `entity_id`,
       e.`action` AS `action`,
       e.`occurred_at` AS `occurred_at`,
       e.`actor_id` AS `actor_id`,
       e.`source` AS `source`,
       e.`correlation_id` AS `correlation_id`,
       CAST(c.`key` AS INTEGER) AS `change_index`,
       json_extract(c.`value`, '$.field') AS `field`,
       CAST(json_extract(c.`value`, '$.old') AS TEXT) AS `old_value`,
       CAST(json_extract(c.`value`, '$.new') AS TEXT) AS `new_value`
FROM `journal_entries` e, json_each(e.`changes`) c;

COMMIT;
