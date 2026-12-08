-- Consolidate trees_files, water_source_files, and chatbot_alerts_files into media.
CREATE TABLE media (
    id INTEGER PRIMARY KEY,
    entity_type TEXT NOT NULL,
    entity_id INTEGER NOT NULL,
    file_id INTEGER NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    added_at INTEGER NOT NULL,
    added_by INTEGER NOT NULL,
    deleted_at INTEGER,
    deleted_by INTEGER
);

INSERT INTO media (id, entity_type, entity_id, file_id, sort_order, added_at, added_by, deleted_at, deleted_by)
SELECT id, 'tree', tree_id, file_id, sort_order, added_at, added_by, deleted_at, deleted_by
FROM trees_files;

INSERT INTO media (entity_type, entity_id, file_id, sort_order, added_at, added_by)
SELECT 'water', water_source_id, file_id, 0, added_at, added_by
FROM water_source_files;

INSERT INTO media (entity_type, entity_id, file_id, sort_order, added_at, added_by)
SELECT 'alert', alert_id, file_id, 0, added_at, added_by
FROM chatbot_alerts_files;

DROP TABLE trees_files;
DROP TABLE water_source_files;
DROP TABLE chatbot_alerts_files;

CREATE UNIQUE INDEX media_entity_file ON media (entity_type, entity_id, file_id);
CREATE INDEX media_entity ON media (entity_type, entity_id);
CREATE INDEX media_file_id ON media (file_id);
