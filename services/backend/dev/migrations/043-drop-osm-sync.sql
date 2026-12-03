-- Remove the legacy in-process OSM sync (ADR 0035). OSM exchange now runs in
-- services/osm-bot; the osm:id tag remains the only OSM data in the app.
BEGIN;

ALTER TABLE trees DROP COLUMN osm_version;
ALTER TABLE trees DROP COLUMN last_sync_at;
ALTER TABLE instances DROP COLUMN osm_bot_id;
ALTER TABLE instances DROP COLUMN enable_osm_pull;
ALTER TABLE instances DROP COLUMN enable_osm_push;
DROP TABLE IF EXISTS osm_trees;

COMMIT;
