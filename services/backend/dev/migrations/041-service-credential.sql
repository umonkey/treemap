-- A revocable deployment credential for machine clients (#329). Only the
-- SHA-256 hash of the secret is stored; the plaintext is printed once by
-- `create-api-token`. The service user holds its permissions through the
-- `service` role.
BEGIN;

CREATE TABLE IF NOT EXISTS `api_tokens` (
    `id` INT NOT NULL,
    `user_id` INT NOT NULL,
    `name` TEXT NOT NULL,
    `token_hash` TEXT NOT NULL,
    `created_at` INT NOT NULL,
    `last_used_at` INT NULL,
    `revoked_at` INT NULL,
    PRIMARY KEY(`id`)
);

CREATE UNIQUE INDEX IF NOT EXISTS `api_tokens_hash` ON `api_tokens` (`token_hash`);

INSERT OR IGNORE INTO roles (id) VALUES ('service');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:edit');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:tag');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'journal:read');

COMMIT;
