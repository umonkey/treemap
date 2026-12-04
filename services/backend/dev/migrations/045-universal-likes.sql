BEGIN;

PRAGMA defer_foreign_keys = ON;

CREATE TABLE `likes_new` (
    `entity_type` TEXT NOT NULL,
    `entity_id` INT NOT NULL,
    `user_id` INT NOT NULL,
    `state` INT NOT NULL DEFAULT '0',
    `updated_at` INT NOT NULL,
    PRIMARY KEY(`entity_type`, `entity_id`, `user_id`)
);

INSERT INTO `likes_new` (`entity_type`, `entity_id`, `user_id`, `state`, `updated_at`)
SELECT 'tree', `tree_id`, `user_id`, `state`, `updated_at`
FROM `likes`;

DROP TABLE `likes`;

ALTER TABLE `likes_new` RENAME TO `likes`;

CREATE INDEX IF NOT EXISTS likes_state ON likes (state);

COMMIT;
