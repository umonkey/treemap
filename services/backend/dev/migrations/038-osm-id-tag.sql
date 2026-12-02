-- Store the OSM node id in tree_tags (#328).
BEGIN;

INSERT OR IGNORE INTO tree_tags (tree_id, key, value, added_at, added_by)
SELECT id, 'osm:id', CAST(osm_id AS TEXT), updated_at, updated_by
FROM trees
WHERE osm_id IS NOT NULL;

DROP INDEX IF EXISTS trees_osm_id;
ALTER TABLE trees DROP COLUMN osm_id;

COMMIT;
