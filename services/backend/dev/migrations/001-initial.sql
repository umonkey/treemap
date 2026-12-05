-- Initial consolidated SQLite schema (v1).

CREATE TABLE IF NOT EXISTS trees (
    `id` INT NOT NULL,
    `lat` REAL NOT NULL,
    `lon` REAL NOT NULL,
    `species` TEXT NOT NULL, -- latin name
    `notes` TEXT NULL,
    `height` REAL NULL,
    `circumference` REAL NULL,
    `diameter` REAL NULL,
    `state` TEXT NOT NULL DEFAULT "alive",
    `added_at` INT NOT NULL,
    `updated_at` INT NOT NULL,
    `updated_by` INT NOT NULL,
    `added_by` INT NOT NULL,
    `thumbnail_file_id` INT NULL,
    `year` INT NULL,
    `address` TEXT NULL,
    `like_count` INT NOT NULL DEFAULT '0',
    `comment_count` INT NOT NULL DEFAULT '0',
    `height_updated_at` INT NOT NULL DEFAULT 0,
    `diameter_updated_at` INT NOT NULL DEFAULT 0,
    `circumference_updated_at` INT NOT NULL DEFAULT 0,
    `images_updated_at` INT NOT NULL DEFAULT 0,
    `observations_updated_at` INT NOT NULL DEFAULT 0,
    `replaces` INT NULL,
    `replaced_by` INT NULL,
    PRIMARY KEY(`id`)
);

CREATE INDEX IF NOT EXISTS trees_lat ON trees (lat);
CREATE INDEX IF NOT EXISTS trees_lon ON trees (lon);
CREATE INDEX IF NOT EXISTS trees_state ON trees (state);
CREATE INDEX IF NOT EXISTS trees_height_updated_at ON trees (height_updated_at);
CREATE INDEX IF NOT EXISTS trees_diameter_updated_at ON trees (diameter_updated_at);
CREATE INDEX IF NOT EXISTS trees_circumference_updated_at ON trees (circumference_updated_at);
CREATE INDEX IF NOT EXISTS trees_images_updated_at ON trees (images_updated_at);
CREATE INDEX IF NOT EXISTS trees_observations_updated_at ON trees (observations_updated_at);


-- Free-form tags keyed by tree: one value per key. The `(key, value)` index
-- supports reverse lookups.
CREATE TABLE IF NOT EXISTS `trees_tags` (
    `tree_id` INT NOT NULL,
    `key` TEXT NOT NULL,
    `value` TEXT NOT NULL,
    `added_at` INT NOT NULL,
    `added_by` INT NOT NULL,
    PRIMARY KEY(`tree_id`, `key`)
);

CREATE INDEX IF NOT EXISTS `trees_tags_lookup` ON `trees_tags` (`key`, `value`);


-- Append-only history of changes to tree entities. New tree property changes
-- are written here; it is the only record of tree attribute history. Triggers
-- reject every update and delete, so the table is append-only.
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


-- User accounts.
CREATE TABLE IF NOT EXISTS users (
    `id` INT NOT NULL,
    `email` TEXT NOT NULL,
    `name` TEXT NOT NULL,
    `picture` TEXT NOT NULL,
    `role` TEXT NOT NULL DEFAULT 'user',
    `trees_count` INT NOT NULL DEFAULT '0',
    `comments_count` INT NOT NULL DEFAULT '0',
    `updates_count` INT NOT NULL DEFAULT '0',
    `files_count` INT NOT NULL DEFAULT '0',
    `last_active_at` INT NOT NULL DEFAULT '0',
    PRIMARY KEY(`id`)
);
CREATE UNIQUE INDEX IF NOT EXISTS users_email ON users (email);


CREATE TABLE IF NOT EXISTS roles (
    `id` TEXT NOT NULL,
    PRIMARY KEY(`id`)
);

CREATE TABLE IF NOT EXISTS permissions (
    `id` TEXT NOT NULL,
    PRIMARY KEY(`id`)
);

CREATE TABLE IF NOT EXISTS role_permissions (
    `role_id` TEXT NOT NULL,
    `permission_id` TEXT NOT NULL,
    PRIMARY KEY(`role_id`, `permission_id`),
    FOREIGN KEY(`role_id`) REFERENCES roles(`id`) ON DELETE CASCADE,
    FOREIGN KEY(`permission_id`) REFERENCES permissions(`id`) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS user_roles (
    `user_id` INT NOT NULL,
    `role_id` TEXT NOT NULL,
    PRIMARY KEY(`user_id`, `role_id`),
    FOREIGN KEY(`user_id`) REFERENCES users(`id`) ON DELETE CASCADE,
    FOREIGN KEY(`role_id`) REFERENCES roles(`id`) ON DELETE CASCADE
);


-- Deployment API credentials. Only the SHA-256 hash of the secret is stored.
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


CREATE TABLE IF NOT EXISTS comments (
    `id` INT NOT NULL,
    `entity_type` TEXT NOT NULL,
    `entity_id` INT NOT NULL,
    `added_at` INT NOT NULL,
    `added_by` INT NULL,
    `message` TEXT NOT NULL,
    PRIMARY KEY(`id`)
);
CREATE INDEX IF NOT EXISTS comments_entity ON comments (entity_type, entity_id);
CREATE INDEX IF NOT EXISTS comments_added_at ON comments (added_at);


CREATE TABLE IF NOT EXISTS queue_messages (
    `id` INT NOT NULL,
    `added_at` INT NOT NULL,
    `available_at` INT NOT NULL,
    `payload` TEXT NOT NULL,
    `attempts` INT NOT NULL DEFAULT '0',
    PRIMARY KEY(`id`)
);
CREATE INDEX IF NOT EXISTS queue_messages_added_at ON queue_messages (added_at);
CREATE INDEX IF NOT EXISTS queue_messages_available_at ON queue_messages (available_at);
CREATE INDEX IF NOT EXISTS queue_messages_attempts ON queue_messages (attempts);


CREATE TABLE IF NOT EXISTS species (
    `name` TEXT NOT NULL,
    `local` TEXT NOT NULL,
    `keywords` TEXT NOT NULL,
    `wikidata_id` TEXT NOT NULL,
    PRIMARY KEY(`name`)
);


CREATE TABLE IF NOT EXISTS likes (
    `entity_type` TEXT NOT NULL,
    `entity_id` INT NOT NULL,
    `user_id` INT NOT NULL,
    `state` INT NOT NULL DEFAULT '0',
    `updated_at` INT NOT NULL,
    PRIMARY KEY(`entity_type`, `entity_id`, `user_id`)
);
CREATE INDEX IF NOT EXISTS likes_state ON likes (state);


CREATE TABLE IF NOT EXISTS observations (
    `id` INT NOT NULL,
    `tree_id` INT NOT NULL,
    `created_by` INT NOT NULL,
    `created_at` INT NOT NULL,
    `bark_damage` INT NOT NULL DEFAULT '0',
    `dry_branches` INT NOT NULL DEFAULT '0',
    `leaking` INT NOT NULL DEFAULT '0',
    `root_damage` INT NOT NULL DEFAULT '0',
    `open_roots` INT NOT NULL DEFAULT '0',
    `topping` INT NOT NULL DEFAULT '0',
    `fungal_bodies` INT NOT NULL DEFAULT '0',
    `vfork` INT NOT NULL DEFAULT '0',
    `cavities` INT NOT NULL DEFAULT '0',
    `vines` INT NOT NULL DEFAULT '0',
    `nests` INT NOT NULL DEFAULT '0',
    `nesting_boxes` INT NOT NULL DEFAULT '0',
    `bug_holes` INT NOT NULL DEFAULT '0',
    `inclined` INT NOT NULL DEFAULT '0',
    PRIMARY KEY(`id`)
);
CREATE INDEX IF NOT EXISTS observations_tree_id ON observations (tree_id);


CREATE TABLE IF NOT EXISTS panoramas (
    `id` INT NOT NULL,
    `storage_key` TEXT,
    `created_at` INT NOT NULL,
    `created_by` INT NOT NULL,
    `image_count` INT NOT NULL DEFAULT 0,
    `file_size` INT NULL,
    `processing_time` INT NULL,
    `status` TEXT NOT NULL DEFAULT 'NEEDS_FILES',
    `title` TEXT NOT NULL,
    `visible` INT NOT NULL DEFAULT 0,
    `source_video_path` TEXT NULL,
    `gpx_path` TEXT NULL,
    `video_timestamp` REAL NULL,
    `lat_offset` REAL NOT NULL DEFAULT 0.0,
    `lon_offset` REAL NOT NULL DEFAULT 0.0,
    `processing_arn` TEXT NULL,
    `processing_status` TEXT NULL,
    `min_lat` REAL NULL,
    `max_lat` REAL NULL,
    `min_lon` REAL NULL,
    `max_lon` REAL NULL,
    `points_json` TEXT NULL,
    `distance` REAL NOT NULL DEFAULT 0.0,
    PRIMARY KEY(`id`)
);

CREATE INDEX IF NOT EXISTS panoramas_created_at ON panoramas (created_at);

CREATE TABLE IF NOT EXISTS panoramas_images (
    id INT NOT NULL,
    panorama_id INT NOT NULL,
    filename TEXT NOT NULL,
    lat REAL NOT NULL,
    lng REAL NOT NULL,
    heading REAL NOT NULL,
    pitch REAL NOT NULL,
    roll REAL NOT NULL,
    hidden INT NOT NULL DEFAULT 0,
    PRIMARY KEY(id)
);

CREATE INDEX IF NOT EXISTS panoramas_images_panorama_id ON panoramas_images (panorama_id);

CREATE TABLE IF NOT EXISTS panoramas_hints (
    `image_id` INT NOT NULL,
    `angle` REAL NOT NULL,
    `user_id` INT NOT NULL,
    `created_at` INT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS panoramas_hints_image_id ON panoramas_hints (image_id);


CREATE TABLE IF NOT EXISTS instances (
    id INTEGER PRIMARY KEY,
    domain TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    email TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    bbox_w REAL,
    bbox_s REAL,
    bbox_e REAL,
    bbox_n REAL
);

CREATE TABLE IF NOT EXISTS emails (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `recipient` TEXT NOT NULL,
    `event_name` TEXT NOT NULL,
    `template_data` TEXT NOT NULL,
    `status` TEXT NOT NULL DEFAULT 'PENDING',
    `attempts` INT NOT NULL DEFAULT 0,
    `last_error` TEXT NULL,
    `created_at` INT NOT NULL,
    `sent_at` INT NULL
);
CREATE INDEX IF NOT EXISTS emails_status ON emails (status);

CREATE TABLE IF NOT EXISTS `chatbot_alerts` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `created_at` INTEGER NOT NULL,
    `created_by` INTEGER NOT NULL,
    `chat_id` INTEGER,
    `message_id` INTEGER,
    `username` TEXT,
    `language_code` TEXT,
    `lat` REAL,
    `lon` REAL,
    `description` TEXT,
    `status` TEXT NOT NULL DEFAULT 'draft',
    `response_text` TEXT,
    `responded_at` INTEGER,
    `reported_at` INTEGER,
    `ping_at` INTEGER
);

CREATE INDEX IF NOT EXISTS `idx_chatbot_alerts_created_at` ON `chatbot_alerts` (`created_at`);
CREATE INDEX IF NOT EXISTS `idx_chatbot_alerts_created_by` ON `chatbot_alerts` (`created_by`);
CREATE INDEX IF NOT EXISTS `idx_chatbot_alerts_reported_at` ON `chatbot_alerts` (`reported_at`);
CREATE INDEX IF NOT EXISTS `idx_chatbot_alerts_status_reported` ON `chatbot_alerts` (`status`, `reported_at`);
CREATE INDEX IF NOT EXISTS `idx_chatbot_alerts_status_ping` ON `chatbot_alerts` (`status`, `ping_at`);

CREATE TABLE IF NOT EXISTS `chatbot_alerts_photos` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `alert_id` INTEGER NOT NULL,
    `photo_path` TEXT NOT NULL,
    FOREIGN KEY (`alert_id`) REFERENCES `chatbot_alerts` (`id`) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS `idx_chatbot_alerts_photos_alert_id` ON `chatbot_alerts_photos` (`alert_id`);

CREATE TABLE IF NOT EXISTS `chatbot_outbox` (
    `id` INTEGER PRIMARY KEY AUTOINCREMENT,
    `chat_id` INTEGER NOT NULL,
    `topic_id` INTEGER,
    `text` TEXT NOT NULL,
    `attachments` TEXT,
    `status` TEXT NOT NULL DEFAULT 'pending', -- 'pending', 'processing', 'sent', 'failed'
    `created_at` INTEGER NOT NULL,
    `sent_at` INTEGER,
    `next_retry_at` INTEGER NOT NULL,
    `attempts` INTEGER NOT NULL DEFAULT 0,
    `error_message` TEXT
);
CREATE INDEX IF NOT EXISTS `idx_chatbot_outbox_status_retry` ON `chatbot_outbox` (`status`, `next_retry_at`);

CREATE TABLE IF NOT EXISTS `water_source` (
    `id` INT NOT NULL PRIMARY KEY,
    `created_at` INT NOT NULL,
    `created_by` INT NOT NULL,
    `updated_at` INT NOT NULL,
    `lat` REAL NOT NULL,
    `lon` REAL NOT NULL,
    `status` TEXT NOT NULL DEFAULT 'operational'
);

CREATE INDEX IF NOT EXISTS `idx_water_source_lat` ON `water_source` (`lat`);
CREATE INDEX IF NOT EXISTS `idx_water_source_lon` ON `water_source` (`lon`);
CREATE INDEX IF NOT EXISTS `idx_water_source_status` ON `water_source` (`status`);

-- Universal file storage.
CREATE TABLE IF NOT EXISTS `files` (
    `id` INTEGER PRIMARY KEY,
    `kind` TEXT NOT NULL,
    `status` TEXT NOT NULL,
    `is_visible` INTEGER NOT NULL DEFAULT 1,
    `created_at` INTEGER NOT NULL,
    `created_by` INTEGER NOT NULL,
    `ready_at` INTEGER,
    `deleted_at` INTEGER,
    `deleted_by` INTEGER
);

CREATE TABLE IF NOT EXISTS `files_variants` (
    `file_id` INTEGER NOT NULL,
    `name` TEXT NOT NULL,
    `key` TEXT NOT NULL,
    `mime_type` TEXT NOT NULL,
    `size_bytes` INTEGER NOT NULL,
    `width` INTEGER,
    `height` INTEGER,
    `created_at` INTEGER NOT NULL,
    PRIMARY KEY (`file_id`, `name`)
);

CREATE TABLE IF NOT EXISTS `trees_files` (
    `id` INTEGER PRIMARY KEY,
    `tree_id` INTEGER NOT NULL,
    `file_id` INTEGER NOT NULL,
    `sort_order` INTEGER NOT NULL DEFAULT 0,
    `added_at` INTEGER NOT NULL,
    `added_by` INTEGER NOT NULL,
    `deleted_at` INTEGER,
    `deleted_by` INTEGER,
    UNIQUE (`tree_id`, `file_id`)
);

CREATE INDEX IF NOT EXISTS `trees_files_tree_id` ON `trees_files` (`tree_id`);

CREATE TABLE IF NOT EXISTS `chatbot_alerts_files` (
    `id` INTEGER PRIMARY KEY,
    `alert_id` INTEGER NOT NULL,
    `file_id` INTEGER NOT NULL,
    `added_at` INTEGER NOT NULL,
    `added_by` INTEGER NOT NULL,
    UNIQUE (`alert_id`, `file_id`)
);

CREATE TABLE IF NOT EXISTS `water_source_files` (
    `id` INTEGER PRIMARY KEY,
    `water_source_id` INTEGER NOT NULL,
    `file_id` INTEGER NOT NULL,
    `added_at` INTEGER NOT NULL,
    `added_by` INTEGER NOT NULL,
    UNIQUE (`water_source_id`, `file_id`)
);

CREATE TABLE IF NOT EXISTS `storage_objects` (
    `bucket`           TEXT NOT NULL,
    `key`              TEXT NOT NULL,
    `size_bytes`       INTEGER NOT NULL,
    `etag`             TEXT,
    `last_modified_at` INTEGER NOT NULL,
    `first_seen_at`    INTEGER NOT NULL,
    `last_seen_at`     INTEGER NOT NULL,
    `missing_since`    INTEGER,
    PRIMARY KEY (`bucket`, `key`)
);

CREATE INDEX IF NOT EXISTS `idx_storage_objects_missing_since`
    ON `storage_objects` (`missing_since`);

-- Default RBAC roles and permissions.
INSERT OR IGNORE INTO roles (id) VALUES ('admin');
INSERT OR IGNORE INTO roles (id) VALUES ('editor');
INSERT OR IGNORE INTO roles (id) VALUES ('user');
INSERT OR IGNORE INTO roles (id) VALUES ('viewer');
INSERT OR IGNORE INTO roles (id) VALUES ('service');

INSERT OR IGNORE INTO permissions (id) VALUES ('comment:create');
INSERT OR IGNORE INTO permissions (id) VALUES ('comment:read');
INSERT OR IGNORE INTO permissions (id) VALUES ('comment:delete');
INSERT OR IGNORE INTO permissions (id) VALUES ('pano:edit');
INSERT OR IGNORE INTO permissions (id) VALUES ('tree:create');
INSERT OR IGNORE INTO permissions (id) VALUES ('tree:delete');
INSERT OR IGNORE INTO permissions (id) VALUES ('tree:edit');
INSERT OR IGNORE INTO permissions (id) VALUES ('user:manage');
INSERT OR IGNORE INTO permissions (id) VALUES ('water:manage');
INSERT OR IGNORE INTO permissions (id) VALUES ('species:manage');
INSERT OR IGNORE INTO permissions (id) VALUES ('instance:manage');
INSERT OR IGNORE INTO permissions (id) VALUES ('alert:create');
INSERT OR IGNORE INTO permissions (id) VALUES ('alert:manage');
INSERT OR IGNORE INTO permissions (id) VALUES ('photo:read');
INSERT OR IGNORE INTO permissions (id) VALUES ('photo:create');
INSERT OR IGNORE INTO permissions (id) VALUES ('photo:manage');
INSERT OR IGNORE INTO permissions (id) VALUES ('tree:tag');
INSERT OR IGNORE INTO permissions (id) VALUES ('journal:read');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) SELECT 'admin', id FROM permissions;

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'tree:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'tree:edit');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'comment:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'comment:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'pano:edit');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'water:manage');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'species:manage');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'alert:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'tree:tag');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'journal:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'photo:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'photo:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'photo:manage');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'tree:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'comment:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'comment:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'alert:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'photo:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'photo:create');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'photo:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'comment:read');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:edit');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:tag');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'journal:read');
