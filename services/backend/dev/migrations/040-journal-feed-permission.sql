BEGIN;

-- Allow the OSM sync service to read the journal feed (#329). The service user
-- holds this permission through its role, and /v1/me only reports explicit
-- grants, so the admin grant must be persisted even though admins bypass the
-- runtime check.
INSERT OR IGNORE INTO permissions (id) VALUES ('journal:read');

INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('admin', 'journal:read');
INSERT OR IGNORE INTO role_permissions (role_id, permission_id) VALUES ('editor', 'journal:read');

COMMIT;
