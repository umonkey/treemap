-- Free-form tags keyed by tree: one value per key. The `(key, value)` index
-- exists for reverse lookups. No cross-tree uniqueness is enforced.
--
-- `tree:tag` gates writing tags. Admins bypass permission checks at runtime, but
-- /v1/me only reports explicitly granted permissions, so the admin grant is
-- persisted as well.

BEGIN;

CREATE TABLE IF NOT EXISTS `tree_tags` (
    `tree_id` INT NOT NULL,
    `key` TEXT NOT NULL,
    `value` TEXT NOT NULL,
    `added_at` INT NOT NULL,
    `added_by` INT NOT NULL,
    PRIMARY KEY(`tree_id`, `key`)
);

CREATE INDEX IF NOT EXISTS `tree_tags_lookup` ON `tree_tags` (`key`, `value`);

INSERT OR IGNORE INTO permissions (id) VALUES ('tree:tag');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('admin', 'tree:tag');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'tree:tag');

COMMIT;