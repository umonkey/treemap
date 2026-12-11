use crate::types::{Error, Result};
use libsql::{params_from_iter, Connection, Transaction, TransactionBehavior, Value};
use log::info;

pub struct Migration {
    pub version: u32,
    pub name: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "001-initial.sql",
        sql: include_str!("../../../dev/migrations/001-initial.sql"),
    },
    Migration {
        version: 2,
        name: "002-drop-schema-migrations.sql",
        sql: include_str!("../../../dev/migrations/002-drop-schema-migrations.sql"),
    },
    Migration {
        version: 3,
        name: "003-drop-users-updates-count.sql",
        sql: include_str!("../../../dev/migrations/003-drop-users-updates-count.sql"),
    },
    Migration {
        version: 4,
        name: "004-add-files-ai-tags.sql",
        sql: include_str!("../../../dev/migrations/004-add-files-ai-tags.sql"),
    },
    Migration {
        version: 5,
        name: "005-add-instance-id.sql",
        sql: include_str!("../../../dev/migrations/005-add-instance-id.sql"),
    },
    Migration {
        version: 6,
        name: "006-generalize-tags.sql",
        sql: include_str!("../../../dev/migrations/006-generalize-tags.sql"),
    },
    Migration {
        version: 7,
        name: "007-add-costs.sql",
        sql: include_str!("../../../dev/migrations/007-add-costs.sql"),
    },
    Migration {
        version: 8,
        name: "008-drop-instance-bbox.sql",
        sql: include_str!("../../../dev/migrations/008-drop-instance-bbox.sql"),
    },
    Migration {
        version: 9,
        name: "009-add-aws-batch-jobs.sql",
        sql: include_str!("../../../dev/migrations/009-add-aws-batch-jobs.sql"),
    },
    Migration {
        version: 10,
        name: "010-drop-queue-messages.sql",
        sql: include_str!("../../../dev/migrations/010-drop-queue-messages.sql"),
    },
    Migration {
        version: 11,
        name: "011-add-instance-is-private.sql",
        sql: include_str!("../../../dev/migrations/011-add-instance-is-private.sql"),
    },
    Migration {
        version: 12,
        name: "012-drop-users-role.sql",
        sql: include_str!("../../../dev/migrations/012-drop-users-role.sql"),
    },
    Migration {
        version: 13,
        name: "013-add-recordings.sql",
        sql: include_str!("../../../dev/migrations/013-add-recordings.sql"),
    },
    Migration {
        version: 14,
        name: "014-add-mcp-tokens.sql",
        sql: include_str!("../../../dev/migrations/014-add-mcp-tokens.sql"),
    },
    Migration {
        version: 15,
        name: "015-consolidate-media.sql",
        sql: include_str!("../../../dev/migrations/015-consolidate-media.sql"),
    },
    Migration {
        version: 16,
        name: "016-add-comments-instance-id.sql",
        sql: include_str!("../../../dev/migrations/016-add-comments-instance-id.sql"),
    },
];

/// Runs any pending SQLite migrations using `PRAGMA user_version`.
pub async fn run_migrations(conn: &Connection) -> Result<()> {
    apply_migrations(conn, MIGRATIONS).await
}

async fn apply_migrations(conn: &Connection, migrations: &[Migration]) -> Result<()> {
    let current = read_user_version(conn).await?;

    if current > 0 && migrations.iter().all(|m| m.version <= current) {
        return Ok(());
    }

    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await
        .map_err(|e| Error::DatabaseQuery(format!("Error starting migration transaction: {e}")))?;

    let mut current = read_user_version_tx(&tx).await?;

    if current == 0 && has_existing_schema(&tx).await? {
        set_user_version(&tx, 1).await?;
        current = 1;
        info!("Stamped pre-versioned database at schema version 1.");
    }

    for migration in migrations {
        if migration.version <= current {
            continue;
        }

        tx.execute_batch(migration.sql).await.map_err(|e| {
            Error::DatabaseQuery(format!(
                "Error applying migration {} (version {}): {e}",
                migration.name, migration.version
            ))
        })?;

        set_user_version(&tx, migration.version).await?;
        current = migration.version;

        info!(
            "Applied database migration {} (version {}).",
            migration.name, migration.version
        );
    }

    tx.commit()
        .await
        .map_err(|e| Error::DatabaseQuery(format!("Error committing database migrations: {e}")))?;

    Ok(())
}

async fn read_user_version(conn: &Connection) -> Result<u32> {
    let mut rows = conn
        .query(
            "PRAGMA user_version;",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .map_err(|e| Error::DatabaseQuery(format!("Error reading PRAGMA user_version: {e}")))?;

    extract_user_version(rows.next().await?).await
}

async fn read_user_version_tx(tx: &Transaction) -> Result<u32> {
    let mut rows = tx
        .query(
            "PRAGMA user_version;",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .map_err(|e| Error::DatabaseQuery(format!("Error reading PRAGMA user_version: {e}")))?;

    extract_user_version(rows.next().await?).await
}

async fn extract_user_version(row: Option<libsql::Row>) -> Result<u32> {
    let row = row
        .ok_or_else(|| Error::DatabaseQuery("PRAGMA user_version returned no rows".to_string()))?;

    let version: i64 = row
        .get(0)
        .map_err(|e| Error::DatabaseQuery(format!("Error decoding PRAGMA user_version: {e}")))?;

    u32::try_from(version)
        .map_err(|_| Error::DatabaseQuery(format!("Invalid PRAGMA user_version: {version}")))
}

async fn has_existing_schema(tx: &Transaction) -> Result<bool> {
    let mut rows = tx
        .query(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'trees';",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .map_err(|e| Error::DatabaseQuery(format!("Error checking existing schema: {e}")))?;

    Ok(rows.next().await?.is_some())
}

async fn set_user_version(tx: &Transaction, version: u32) -> Result<()> {
    tx.execute_batch(&format!("PRAGMA user_version = {version};"))
        .await
        .map_err(|e| {
            Error::DatabaseQuery(format!(
                "Error setting PRAGMA user_version = {version}: {e}"
            ))
        })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::database::sqlite_database::SqliteDatabase;
    use libsql::Builder;

    #[test]
    fn test_migrations_are_sequential() {
        for (idx, migration) in MIGRATIONS.iter().enumerate() {
            assert_eq!(migration.version, (idx + 1) as u32);
            assert!(!migration.sql.trim().is_empty());
        }
    }

    #[tokio::test]
    async fn test_run_migrations_initializes_fresh_database_and_is_idempotent() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        assert_eq!(read_user_version(&conn).await.expect("initial version"), 0);

        run_migrations(&conn).await.expect("first migration run");
        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        // Second run must be a no-op.
        run_migrations(&conn).await.expect("second migration run");
        assert_eq!(
            read_user_version(&conn).await.expect("version after noop"),
            MIGRATIONS.len() as u32
        );
    }

    #[tokio::test]
    async fn test_pre_versioned_database_stamps_v1_and_runs_newer_migrations() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        // Simulate a legacy database created before PRAGMA user_version tracking.
        conn.execute_batch(
            "CREATE TABLE trees (id INT PRIMARY KEY);
             CREATE TABLE schema_migrations (id TEXT PRIMARY KEY, applied_at INT NOT NULL);",
        )
        .await
        .expect("legacy schema");

        assert_eq!(read_user_version(&conn).await.expect("legacy version"), 0);

        let extra = [
            Migration {
                version: 1,
                name: "001-initial.sql",
                sql: "SELECT 1;",
            },
            Migration {
                version: 2,
                name: "002-drop-schema-migrations.sql",
                sql: "DROP TABLE IF EXISTS schema_migrations;",
            },
            Migration {
                version: 3,
                name: "003-test-col.sql",
                sql: "ALTER TABLE trees ADD COLUMN note TEXT;",
            },
        ];

        apply_migrations(&conn, &extra)
            .await
            .expect("upgrade legacy db");

        assert_eq!(read_user_version(&conn).await.expect("upgraded version"), 3);

        let mut rows = conn
            .query(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_migrations';",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("check dropped table");
        assert!(rows.next().await.expect("row").is_none());
    }

    #[tokio::test]
    async fn test_migration_005_backfills_non_empty_journal_entries_and_preserves_trigger() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..4])
            .await
            .expect("apply migrations 1..=4");

        conn.execute(
            "INSERT INTO instances (id, domain, name, email) VALUES (42, 'yerevan.treemaps.app', 'Yerevan', 'info@treemaps.app');",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert primary instance");

        conn.execute(
            "INSERT INTO journal_entries (id, entity_kind, entity_id, action, occurred_at, actor_id, source, correlation_id, changes)
             VALUES (1, 'tree', '100', 'create', 1700000000, 1, 'api', NULL, '{}');",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert journal entry before migration 5");

        run_migrations(&conn)
            .await
            .expect("apply migration 5 on non-empty journal_entries");

        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        let mut rows = conn
            .query(
                "SELECT instance_id FROM journal_entries WHERE id = 1;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query backfilled journal entry");

        let row = rows.next().await.expect("row").expect("journal entry row");
        let instance_id: i64 = row.get(0).expect("instance_id");
        assert_eq!(instance_id, 42);

        let err = conn
            .execute(
                "UPDATE journal_entries SET action = 'update' WHERE id = 1;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect_err("journal_entries_no_update trigger must remain active");

        assert!(
            err.to_string().contains("journal_entries is append-only"),
            "unexpected error: {err}"
        );
    }

    #[tokio::test]
    async fn test_migration_006_generalizes_trees_tags_to_tags() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..5])
            .await
            .expect("apply migrations 1..=5");

        conn.execute(
            "INSERT INTO trees (id, instance_id, lat, lon, species, added_at, updated_at, updated_by, added_by)
             VALUES (124, 2, 40.18, 44.51, 'Quercus', 1700000000, 1700000000, 7, 7);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert tree row before migration 6");

        conn.execute(
            "INSERT INTO trees_tags (tree_id, key, value, added_at, added_by)
             VALUES
                 (123, 'osm:id', '456', 1700000000, 7),
                 (124, 'osm:id', '789', 1700000001, 8);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert trees_tags rows before migration 6");

        run_migrations(&conn)
            .await
            .expect("apply migration 6 on non-empty trees_tags");

        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        let mut old_table = conn
            .query(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'trees_tags';",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("check dropped trees_tags");
        assert!(old_table.next().await.expect("row").is_none());

        let mut rows = conn
            .query(
                "SELECT instance_id, entity_type, entity_id, key, value, added_at, added_by
                 FROM tags
                 ORDER BY entity_id;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query migrated tags");

        let orphaned_row = rows.next().await.expect("row").expect("orphaned tag row");
        assert_eq!(orphaned_row.get::<i64>(0).expect("instance_id"), 1);
        assert_eq!(orphaned_row.get::<String>(1).expect("entity_type"), "tree");
        assert_eq!(orphaned_row.get::<i64>(2).expect("entity_id"), 123);
        assert_eq!(orphaned_row.get::<String>(3).expect("key"), "osm:id");
        assert_eq!(orphaned_row.get::<String>(4).expect("value"), "456");
        assert_eq!(orphaned_row.get::<i64>(5).expect("added_at"), 1700000000);
        assert_eq!(orphaned_row.get::<i64>(6).expect("added_by"), 7);

        let tree_row = rows.next().await.expect("row").expect("tree tag row");
        assert_eq!(tree_row.get::<i64>(0).expect("instance_id"), 2);
        assert_eq!(tree_row.get::<String>(1).expect("entity_type"), "tree");
        assert_eq!(tree_row.get::<i64>(2).expect("entity_id"), 124);
        assert_eq!(tree_row.get::<String>(3).expect("key"), "osm:id");
        assert_eq!(tree_row.get::<String>(4).expect("value"), "789");
        assert_eq!(tree_row.get::<i64>(5).expect("added_at"), 1700000001);
        assert_eq!(tree_row.get::<i64>(6).expect("added_by"), 8);

        assert!(rows.next().await.expect("no extra rows").is_none());
    }

    #[tokio::test]
    async fn test_migration_008_drops_instance_bbox_columns() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..7])
            .await
            .expect("apply migrations 1..=7");

        conn.execute(
            "INSERT INTO instances (id, domain, name, email, bbox_w, bbox_s, bbox_e, bbox_n)
             VALUES (99, 'test.treemaps.app', 'Test', 'info@treemaps.app', 1.0, 2.0, 3.0, 4.0);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert instance before migration 8");

        run_migrations(&conn).await.expect("apply migration 8");

        let mut cols = conn
            .query(
                "PRAGMA table_info(instances);",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query instances columns");

        let mut col_names = Vec::new();
        while let Some(row) = cols.next().await.expect("row") {
            col_names.push(row.get::<String>(1).expect("col name"));
        }

        for dropped in ["bbox_w", "bbox_s", "bbox_e", "bbox_n"] {
            assert!(
                !col_names.contains(&dropped.to_string()),
                "column {dropped} should have been dropped"
            );
        }

        let mut rows = conn
            .query(
                "SELECT domain FROM instances WHERE id = 99;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query preserved instance");
        let row = rows.next().await.expect("row").expect("instance row");
        assert_eq!(row.get::<String>(0).expect("domain"), "test.treemaps.app");
    }

    #[tokio::test]
    async fn test_migration_010_drops_queue_messages_table() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..9])
            .await
            .expect("apply migrations 1..=9");

        conn.execute(
            "INSERT INTO queue_messages (id, added_at, available_at, payload, attempts)
             VALUES (1, 1700000000, 1700000000, '{}', 0);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert queue message before migration 10");

        run_migrations(&conn).await.expect("apply migration 10");

        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        let mut rows = conn
            .query(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'queue_messages';",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("check dropped queue_messages");

        assert!(rows.next().await.expect("row").is_none());
    }

    #[tokio::test]
    async fn test_migration_012_drops_users_role_column() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..11])
            .await
            .expect("apply migrations 1..=11");

        conn.execute(
            "INSERT INTO users (id, email, name, picture, role)
             VALUES (42, 'user@example.com', 'Test User', 'https://example.com/pic.png', 'admin');",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert user before migration 12");

        run_migrations(&conn).await.expect("apply migration 12");

        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        let mut cols = conn
            .query(
                "PRAGMA table_info(users);",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query users columns");

        let mut col_names = Vec::new();
        while let Some(row) = cols.next().await.expect("row") {
            col_names.push(row.get::<String>(1).expect("col name"));
        }

        assert!(
            !col_names.contains(&"role".to_string()),
            "column role should have been dropped"
        );

        let mut rows = conn
            .query(
                "SELECT email FROM users WHERE id = 42;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query preserved user");
        let row = rows.next().await.expect("row").expect("user row");
        assert_eq!(row.get::<String>(0).expect("email"), "user@example.com");
    }

    #[tokio::test]
    async fn test_migration_015_consolidates_media() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..14])
            .await
            .expect("apply migrations 1..=14");

        conn.execute(
            "INSERT INTO trees_files (id, tree_id, file_id, sort_order, added_at, added_by, deleted_at, deleted_by)
             VALUES (10, 100, 200, 2, 1700000000, 7, NULL, NULL),
                    (11, 100, 201, 3, 1700000001, 7, 1700000002, 8);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert trees_files");

        conn.execute(
            "INSERT INTO water_source_files (id, water_source_id, file_id, added_at, added_by)
             VALUES (10, 300, 400, 1700000003, 9);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert water_source_files");

        conn.execute(
            "INSERT INTO chatbot_alerts_files (id, alert_id, file_id, added_at, added_by)
             VALUES (10, 500, 600, 1700000004, 10);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert chatbot_alerts_files");

        run_migrations(&conn).await.expect("apply migration 15");

        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        for legacy in ["trees_files", "water_source_files", "chatbot_alerts_files"] {
            let mut old = conn
                .query(
                    &format!(
                        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '{legacy}';"
                    ),
                    params_from_iter(std::iter::empty::<Value>()),
                )
                .await
                .expect("check dropped table");
            assert!(
                old.next().await.expect("row").is_none(),
                "{legacy} should be dropped"
            );
        }

        let mut rows = conn
            .query(
                "SELECT id, entity_type, entity_id, file_id, sort_order, added_at, added_by, deleted_at, deleted_by
                 FROM media
                 ORDER BY entity_type, entity_id, file_id;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query media");

        let alert = rows.next().await.expect("row").expect("alert row");
        assert_eq!(alert.get::<String>(1).expect("entity_type"), "alert");
        assert_eq!(alert.get::<i64>(2).expect("entity_id"), 500);
        assert_eq!(alert.get::<i64>(3).expect("file_id"), 600);
        assert_eq!(alert.get::<i64>(4).expect("sort_order"), 0);

        let tree_active = rows.next().await.expect("row").expect("tree active row");
        assert_eq!(tree_active.get::<i64>(0).expect("id"), 10);
        assert_eq!(tree_active.get::<String>(1).expect("entity_type"), "tree");
        assert_eq!(tree_active.get::<i64>(2).expect("entity_id"), 100);
        assert_eq!(tree_active.get::<i64>(3).expect("file_id"), 200);
        assert_eq!(tree_active.get::<i64>(4).expect("sort_order"), 2);
        assert_eq!(tree_active.get::<Option<i64>>(7).expect("deleted_at"), None);

        let tree_deleted = rows.next().await.expect("row").expect("tree deleted row");
        assert_eq!(tree_deleted.get::<i64>(0).expect("id"), 11);
        assert_eq!(tree_deleted.get::<String>(1).expect("entity_type"), "tree");
        assert_eq!(
            tree_deleted.get::<Option<i64>>(7).expect("deleted_at"),
            Some(1700000002)
        );
        assert_eq!(
            tree_deleted.get::<Option<i64>>(8).expect("deleted_by"),
            Some(8)
        );

        let water = rows.next().await.expect("row").expect("water row");
        assert_eq!(water.get::<String>(1).expect("entity_type"), "water");
        assert_eq!(water.get::<i64>(2).expect("entity_id"), 300);
        assert_eq!(water.get::<i64>(3).expect("file_id"), 400);
        assert_eq!(water.get::<i64>(4).expect("sort_order"), 0);

        assert!(rows.next().await.expect("no extra rows").is_none());
    }

    #[tokio::test]
    async fn test_migration_016_adds_comments_instance_id() {
        let path = SqliteDatabase::get_temporary_path().expect("temporary database path");
        let db = Builder::new_local(&path).build().await.expect("db");
        let conn = db.connect().expect("conn");

        apply_migrations(&conn, &MIGRATIONS[..15])
            .await
            .expect("apply migrations 1..=15");

        conn.execute(
            "INSERT INTO instances (id, domain, name, email)
             VALUES (1, 'yerevan.treemaps.app', 'Yerevan', 'info@treemaps.app'),
                    (2, 'other.treemaps.app', 'Other', 'other@treemaps.app');",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert instances");

        conn.execute(
            "INSERT INTO trees (id, instance_id, lat, lon, species, added_at, updated_at, updated_by, added_by)
             VALUES (100, 2, 40.18, 44.51, 'Quercus robur', 1700000000, 1700000000, 1, 1);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert tree");

        conn.execute(
            "INSERT INTO water_source (id, instance_id, created_at, created_by, updated_at, lat, lon)
             VALUES (200, 2, 1700000000, 1, 1700000000, 40.18, 44.51);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert water_source");

        conn.execute(
            "INSERT INTO panoramas (id, instance_id, created_at, created_by, title)
             VALUES (300, 2, 1700000000, 1, 'Test Panorama');",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert panorama");

        conn.execute(
            "INSERT INTO chatbot_alerts (id, instance_id, created_at, created_by)
             VALUES (400, 2, 1700000000, 1);",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert chatbot_alert");

        conn.execute(
            "INSERT INTO comments (id, entity_type, entity_id, added_at, added_by, message)
             VALUES (1, 'tree', 100, 1700000001, 1, 'tree comment'),
                    (2, 'water', 200, 1700000002, 1, 'water comment'),
                    (3, 'panorama', 300, 1700000003, 1, 'panorama comment'),
                    (4, 'alert', 400, 1700000004, 1, 'alert comment'),
                    (5, 'tree', 9999, 1700000005, 1, 'orphaned comment');",
            params_from_iter(std::iter::empty::<Value>()),
        )
        .await
        .expect("insert comments");

        run_migrations(&conn).await.expect("apply migration 16");

        assert_eq!(
            read_user_version(&conn).await.expect("migrated version"),
            MIGRATIONS.len() as u32
        );

        let mut cols = conn
            .query(
                "PRAGMA table_info(comments);",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query comments columns");

        let mut col_names = Vec::new();

        while let Some(row) = cols.next().await.expect("row") {
            col_names.push(row.get::<String>(1).expect("col name"));
        }

        assert!(
            col_names.contains(&"instance_id".to_string()),
            "column instance_id should exist on comments"
        );

        let mut idx = conn
            .query(
                "SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = 'comments_instance_added_at' AND tbl_name = 'comments';",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query comments index");

        assert!(
            idx.next().await.expect("row").is_some(),
            "comments_instance_added_at index should exist"
        );

        let mut rows = conn
            .query(
                "SELECT id, instance_id FROM comments ORDER BY id;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("query comments");

        let expected = [(1, 2), (2, 2), (3, 2), (4, 2), (5, 1)];

        for (expected_id, expected_instance_id) in expected {
            let row = rows.next().await.expect("row").expect("comment row");
            assert_eq!(row.get::<i64>(0).expect("id"), expected_id);
            assert_eq!(
                row.get::<i64>(1).expect("instance_id"),
                expected_instance_id
            );
        }

        assert!(rows.next().await.expect("no extra rows").is_none());
    }
}
