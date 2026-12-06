CREATE TABLE IF NOT EXISTS `costs` (
    `id` INTEGER PRIMARY KEY,
    `instance_id` INTEGER NOT NULL,
    `added_at` INTEGER NOT NULL,
    `cost_micro_usd` INTEGER NOT NULL,
    `reason` TEXT NOT NULL,
    `entity_type` TEXT,
    `entity_id` INTEGER
);

CREATE INDEX IF NOT EXISTS `idx_costs_instance_added_at`
    ON `costs` (`instance_id`, `added_at`);

CREATE INDEX IF NOT EXISTS `idx_costs_entity`
    ON `costs` (`entity_type`, `entity_id`);
