ALTER TABLE instances ADD COLUMN is_private INTEGER NOT NULL DEFAULT 0;

INSERT OR IGNORE INTO permissions (id) VALUES ('tree:read');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('admin', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:read');
