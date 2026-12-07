CREATE TABLE IF NOT EXISTS `mcp_tokens` (
    `id` INT NOT NULL,
    `user_id` INT NOT NULL,
    `name` TEXT NOT NULL,
    `token_hash` TEXT NOT NULL,
    `token_hint` TEXT NOT NULL,
    `created_at` INT NOT NULL,
    `last_used_at` INT NULL,
    `request_count` INT NOT NULL DEFAULT 0,
    PRIMARY KEY(`id`)
);

CREATE UNIQUE INDEX IF NOT EXISTS `mcp_tokens_hash` ON `mcp_tokens` (`token_hash`);
CREATE INDEX IF NOT EXISTS `mcp_tokens_user` ON `mcp_tokens` (`user_id`);
