-- Add instance_id to tenant-scoped tables and scope users.email uniqueness per instance.

-- Rebuild users to replace UNIQUE(email) with UNIQUE(instance_id, email).
CREATE TABLE users_new (
    `id` INT NOT NULL,
    `instance_id` INT NOT NULL DEFAULT 1,
    `email` TEXT NOT NULL,
    `name` TEXT NOT NULL,
    `picture` TEXT NOT NULL,
    `role` TEXT NOT NULL DEFAULT 'user',
    `trees_count` INT NOT NULL DEFAULT '0',
    `comments_count` INT NOT NULL DEFAULT '0',
    `files_count` INT NOT NULL DEFAULT '0',
    `last_active_at` INT NOT NULL DEFAULT '0',
    PRIMARY KEY(`id`)
);

INSERT INTO users_new (
    id,
    instance_id,
    email,
    name,
    picture,
    role,
    trees_count,
    comments_count,
    files_count,
    last_active_at
)
SELECT
    id,
    COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1),
    email,
    name,
    picture,
    role,
    trees_count,
    comments_count,
    files_count,
    last_active_at
FROM users;

DROP TABLE users;
ALTER TABLE users_new RENAME TO users;

CREATE UNIQUE INDEX IF NOT EXISTS users_instance_email ON users (instance_id, email);
CREATE INDEX IF NOT EXISTS users_instance_id ON users (instance_id);

-- Add instance_id to primary tenant-owned tables.
ALTER TABLE trees ADD COLUMN instance_id INT NOT NULL DEFAULT 1;
CREATE INDEX IF NOT EXISTS trees_instance_id ON trees (instance_id);

ALTER TABLE water_source ADD COLUMN instance_id INT NOT NULL DEFAULT 1;
CREATE INDEX IF NOT EXISTS idx_water_source_instance_id ON water_source (instance_id);

ALTER TABLE files ADD COLUMN instance_id INTEGER NOT NULL DEFAULT 1;
CREATE INDEX IF NOT EXISTS idx_files_instance_id ON files (instance_id);

ALTER TABLE chatbot_alerts ADD COLUMN instance_id INTEGER NOT NULL DEFAULT 1;
CREATE INDEX IF NOT EXISTS idx_chatbot_alerts_instance_id ON chatbot_alerts (instance_id);

ALTER TABLE panoramas ADD COLUMN instance_id INT NOT NULL DEFAULT 1;
CREATE INDEX IF NOT EXISTS panoramas_instance_id ON panoramas (instance_id);

ALTER TABLE journal_entries ADD COLUMN instance_id INT NOT NULL DEFAULT 1;
CREATE INDEX IF NOT EXISTS journal_entries_instance_occurred_at
    ON journal_entries (instance_id, occurred_at, id);

-- Backfill existing rows to the primary instance when present.
UPDATE trees SET instance_id = COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1);
UPDATE water_source SET instance_id = COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1);
UPDATE files SET instance_id = COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1);
UPDATE chatbot_alerts SET instance_id = COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1);
UPDATE panoramas SET instance_id = COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1);

DROP TRIGGER IF EXISTS `journal_entries_no_update`;
UPDATE journal_entries SET instance_id = COALESCE((SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'), (SELECT MIN(id) FROM instances), 1);
CREATE TRIGGER IF NOT EXISTS `journal_entries_no_update`
BEFORE UPDATE ON `journal_entries`
BEGIN
    SELECT RAISE(ABORT, 'journal_entries is append-only');
END;
