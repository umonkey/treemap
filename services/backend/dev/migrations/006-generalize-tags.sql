-- Generalize trees_tags to an entity-agnostic tags table.
CREATE TABLE `tags` (
    `instance_id` INT NOT NULL DEFAULT 1,
    `entity_type` TEXT NOT NULL,
    `entity_id` INT NOT NULL,
    `key` TEXT NOT NULL,
    `value` TEXT NOT NULL,
    `added_at` INT NOT NULL,
    `added_by` INT NOT NULL,
    PRIMARY KEY(`entity_type`, `entity_id`, `key`)
);

INSERT INTO `tags` (`instance_id`, `entity_type`, `entity_id`, `key`, `value`, `added_at`, `added_by`)
SELECT COALESCE(t.`instance_id`, 1), 'tree', tt.`tree_id`, tt.`key`, tt.`value`, tt.`added_at`, tt.`added_by`
FROM `trees_tags` tt
LEFT JOIN `trees` t ON t.`id` = tt.`tree_id`;

DROP TABLE `trees_tags`;

CREATE INDEX IF NOT EXISTS `tags_lookup` ON `tags` (`entity_type`, `key`, `value`);
CREATE INDEX IF NOT EXISTS `tags_instance_lookup` ON `tags` (`instance_id`, `entity_type`, `key`, `value`);
