-- Add instance_id to comments, backfill from parent entities, and index (instance_id, added_at).

ALTER TABLE comments ADD COLUMN instance_id INT NOT NULL DEFAULT 1;

UPDATE comments
SET instance_id = COALESCE(
    CASE entity_type
        WHEN 'tree' THEN (SELECT instance_id FROM trees WHERE id = comments.entity_id)
        WHEN 'water' THEN (SELECT instance_id FROM water_source WHERE id = comments.entity_id)
        WHEN 'panorama' THEN (SELECT instance_id FROM panoramas WHERE id = comments.entity_id)
        WHEN 'alert' THEN (SELECT instance_id FROM chatbot_alerts WHERE id = comments.entity_id)
    END,
    (SELECT id FROM instances WHERE domain = 'yerevan.treemaps.app'),
    (SELECT MIN(id) FROM instances),
    1
);

CREATE INDEX IF NOT EXISTS comments_instance_added_at ON comments (instance_id, added_at);
