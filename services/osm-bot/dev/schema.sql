-- OSM sync bot state. This database is rebuildable from Overpass and the app's
-- tag listing; it is deliberately independent from the application database.

CREATE TABLE IF NOT EXISTS osm_trees (
    `id` INTEGER NOT NULL,
    `lat` REAL NOT NULL,
    `lon` REAL NOT NULL,
    `genus` TEXT NULL,
    `species` TEXT NULL,
    `species_wikidata` TEXT NULL,
    `height` REAL NULL,
    `circumference` REAL NULL,
    `diameter_crown` REAL NULL,
    `image` TEXT NULL,
    `version` INTEGER NOT NULL DEFAULT 0,
    `timestamp` TEXT NOT NULL DEFAULT '',
    `user_id` INTEGER NOT NULL DEFAULT 0,
    `user_name` TEXT NOT NULL DEFAULT '',
    `visible` INTEGER NOT NULL DEFAULT 1,
    `last_seen_at` INTEGER NULL,
    PRIMARY KEY(`id`)
);

CREATE INDEX IF NOT EXISTS osm_trees_lat ON osm_trees (lat);
CREATE INDEX IF NOT EXISTS osm_trees_lon ON osm_trees (lon);
CREATE INDEX IF NOT EXISTS osm_trees_visible ON osm_trees (visible);
CREATE INDEX IF NOT EXISTS osm_trees_last_seen_at ON osm_trees (last_seen_at);

CREATE TABLE IF NOT EXISTS tree_map (
    `osm_id` INTEGER NOT NULL,
    `tree_id` INTEGER NOT NULL,
    `version` INTEGER NOT NULL DEFAULT 0,
    `last_sync_at` INTEGER NOT NULL DEFAULT 0,
    `visible` INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY(`osm_id`)
);

CREATE INDEX IF NOT EXISTS tree_map_tree_id ON tree_map (tree_id);

CREATE TABLE IF NOT EXISTS journal_cursor (
    `id` INTEGER NOT NULL CHECK (id = 1),
    `occurred_at` INTEGER NOT NULL DEFAULT 0,
    `entry_id` INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(`id`)
);

CREATE TABLE IF NOT EXISTS pending_changesets (
    `changeset_id` INTEGER NOT NULL,
    `comment` TEXT NOT NULL,
    `opened_at` INTEGER NOT NULL,
    `closed_at` INTEGER NULL,
    PRIMARY KEY(`changeset_id`)
);

CREATE TABLE IF NOT EXISTS pending_nodes (
    `id` INTEGER NOT NULL,
    `changeset_id` INTEGER NOT NULL,
    `tree_id` INTEGER NOT NULL,
    `lat` REAL NOT NULL,
    `lon` REAL NOT NULL,
    `osm_id` INTEGER NULL,
    PRIMARY KEY(`id`)
);

CREATE INDEX IF NOT EXISTS pending_nodes_changeset ON pending_nodes (changeset_id);
CREATE INDEX IF NOT EXISTS pending_nodes_tree_id ON pending_nodes (tree_id);

CREATE TABLE IF NOT EXISTS push_queue (
    `tree_id` INTEGER NOT NULL,
    `queued_at` INTEGER NOT NULL,
    PRIMARY KEY(`tree_id`)
);

CREATE TABLE IF NOT EXISTS meta (
    `key` TEXT NOT NULL,
    `value` INTEGER NOT NULL,
    PRIMARY KEY(`key`)
);
