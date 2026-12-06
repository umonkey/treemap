CREATE TABLE IF NOT EXISTS `recordings` (
    `id` INTEGER PRIMARY KEY,
    `instance_id` INTEGER NOT NULL,
    `user_id` INTEGER NOT NULL,
    `entity_type` TEXT NOT NULL,
    `entity_id` INTEGER NOT NULL,
    `added_at` INTEGER NOT NULL,
    `processed_at` INTEGER,
    `text` TEXT,
    `file_path` TEXT
);

CREATE INDEX IF NOT EXISTS `idx_recordings_instance_added_at`
    ON `recordings` (`instance_id`, `added_at`);

CREATE INDEX IF NOT EXISTS `idx_recordings_entity`
    ON `recordings` (`entity_type`, `entity_id`);

CREATE INDEX IF NOT EXISTS `idx_recordings_processed_at`
    ON `recordings` (`processed_at`);
