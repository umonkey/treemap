ALTER TABLE files ADD COLUMN ai_category TEXT;
ALTER TABLE files ADD COLUMN ai_tags TEXT;
ALTER TABLE files ADD COLUMN ai_description TEXT;
ALTER TABLE files ADD COLUMN ai_model TEXT;
ALTER TABLE files ADD COLUMN ai_tagged_at INTEGER;

CREATE INDEX IF NOT EXISTS idx_files_ai_category ON files (ai_category);
