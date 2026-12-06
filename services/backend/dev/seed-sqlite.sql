-- SQLite database seed for the tree map.
-- Adds some sample data to test the API with.

INSERT INTO trees (id, lat, lon, species, notes, added_at, updated_at, updated_by, added_by) VALUES (1, 40.181389, 44.514444, 'Betula', 'An old birch', 1712853785, 1712853785, 1, 1);
INSERT INTO trees (id, lat, lon, species, notes, added_at, updated_at, updated_by, added_by) VALUES (2, 38.7749, -123.4194, 'Quercus', 'The Great Oak', 1712853785, 1712853785, 1, 1);
INSERT INTO trees (id, lat, lon, species, notes, added_at, updated_at, updated_by, added_by) VALUES (3, 39.7749, -124.4194, 'Pinus', 'Twin Pines', 1712853785, 1712853785, 1, 1);

-- Instances (tenants).
-- Ids 1 and 2 mirror dev/migrations/001-initial.sql.
INSERT OR REPLACE INTO instances (id, domain, name, description, email, enabled) VALUES
    (1, 'localhost', 'Trees of Yerevan [dev]', 'The local development version of the app.', 'vladimir@kanachyerevan.am', 1),
    (2, 'yerevan.treemaps.app', 'Trees of Yerevan', 'The public crowd-sourced map of all trees in Yerevan.', 'vladimir@kanachyerevan.am', 1),
    (3, 'spain.localhost', 'Trees of Spain [dev]', 'The local development instance for Spain.', 'vladimir@kanachyerevan.am', 1);

-- Default RBAC data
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
INSERT OR IGNORE INTO permissions (id) VALUES ('tree:read');
INSERT OR IGNORE INTO permissions (id) VALUES ('journal:read');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('admin', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('admin', 'journal:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'journal:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:edit');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'tree:tag');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('service', 'journal:read');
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
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'tree:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'comment:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'comment:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'alert:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'photo:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'photo:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'photo:manage');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'photo:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('user', 'photo:create');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'photo:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'comment:read');
