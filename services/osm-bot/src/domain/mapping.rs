//! The node-id to tree-id mapping.
//!
//! The app's `osm:id` tag is the display copy; this table is the bot's own
//! authoritative mapping and is rebuilt from that tag on every start.

use crate::database::BotDatabase;
use crate::database::DbRow;
use libsql::Value;

const TABLE: &str = "tree_map";

#[derive(Clone, Debug, PartialEq)]
pub struct TreeMap {
    pub osm_id: u64,
    pub tree_id: u64,
    pub version: u64,
    pub last_sync_at: u64,
    pub visible: bool,
}

impl TreeMap {
    fn from_row(row: &DbRow) -> anyhow::Result<Self> {
        Ok(Self {
            osm_id: row.integer("osm_id")? as u64,
            tree_id: row.integer("tree_id")? as u64,
            version: row.integer("version")? as u64,
            last_sync_at: row.integer("last_sync_at")? as u64,
            visible: row.boolean("visible")?,
        })
    }
}

#[derive(Clone)]
pub struct MappingRepository {
    db: BotDatabase,
}

impl MappingRepository {
    pub fn new(db: &BotDatabase) -> Self {
        Self { db: db.clone() }
    }

    pub async fn get_by_osm(&self, osm_id: u64) -> anyhow::Result<Option<TreeMap>> {
        let row = self
            .db
            .fetch_one(
                &format!("SELECT * FROM {TABLE} WHERE osm_id = ?"),
                vec![Value::from(osm_id as i64)],
            )
            .await?;

        row.map(|row| TreeMap::from_row(&row)).transpose()
    }

    pub async fn get_by_tree(&self, tree_id: u64) -> anyhow::Result<Option<TreeMap>> {
        let row = self
            .db
            .fetch_one(
                &format!("SELECT * FROM {TABLE} WHERE tree_id = ?"),
                vec![Value::from(tree_id as i64)],
            )
            .await?;

        row.map(|row| TreeMap::from_row(&row)).transpose()
    }

    pub async fn upsert(&self, mapping: &TreeMap) -> anyhow::Result<()> {
        let sql = format!(
            "INSERT INTO {TABLE} (osm_id, tree_id, version, last_sync_at, visible) \
             VALUES (?, ?, ?, ?, ?) \
             ON CONFLICT(osm_id) DO UPDATE SET \
              tree_id = excluded.tree_id, version = excluded.version, \
              last_sync_at = excluded.last_sync_at, visible = excluded.visible"
        );

        self.db
            .execute(
                &sql,
                vec![
                    Value::from(mapping.osm_id as i64),
                    Value::from(mapping.tree_id as i64),
                    Value::from(mapping.version as i64),
                    Value::from(mapping.last_sync_at as i64),
                    Value::from(mapping.visible),
                ],
            )
            .await?;

        Ok(())
    }

    /// Records the mapping declared by the app's `osm:id` tag.
    ///
    /// One tree can only carry one node, so a stale row for the same tree with
    /// a different node is dropped. The stored sync version is preserved when
    /// the node is already known; a rebuilt row starts at zero until the next
    /// pull.
    pub async fn upsert_from_tag(&self, tree_id: u64, osm_id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("DELETE FROM {TABLE} WHERE tree_id = ? AND osm_id != ?"),
                vec![Value::from(tree_id as i64), Value::from(osm_id as i64)],
            )
            .await?;

        self.db
            .execute(
                &format!(
                    "INSERT INTO {TABLE} (osm_id, tree_id, version, last_sync_at, visible) \
                     VALUES (?, ?, 0, 0, 1) \
                     ON CONFLICT(osm_id) DO UPDATE SET tree_id = excluded.tree_id"
                ),
                vec![Value::from(osm_id as i64), Value::from(tree_id as i64)],
            )
            .await?;

        Ok(())
    }

    pub async fn remove_by_osm(&self, osm_id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("DELETE FROM {TABLE} WHERE osm_id = ?"),
                vec![Value::from(osm_id as i64)],
            )
            .await?;

        Ok(())
    }

    pub async fn remove_by_tree(&self, tree_id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("DELETE FROM {TABLE} WHERE tree_id = ?"),
                vec![Value::from(tree_id as i64)],
            )
            .await?;

        Ok(())
    }

    /// Moves the source tree's node to the merge target.
    ///
    /// When the target already has its own node, the app dropped the source's
    /// `osm:id` tag on merge, so the source mapping is removed and the node is
    /// left alone in OSM.
    pub async fn repoint(&self, source_tree_id: u64, target_tree_id: u64) -> anyhow::Result<bool> {
        let Some(source) = self.get_by_tree(source_tree_id).await? else {
            return Ok(false);
        };

        if self.get_by_tree(target_tree_id).await?.is_some() {
            self.remove_by_osm(source.osm_id).await?;

            return Ok(false);
        }

        self.upsert(&TreeMap {
            tree_id: target_tree_id,
            ..source
        })
        .await?;

        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup(name: &str) -> MappingRepository {
        let path =
            std::env::temp_dir().join(format!("osm-bot-map-{name}-{}.sqlite", std::process::id()));

        let _ = std::fs::remove_file(&path);

        let db = BotDatabase::open(path.to_str().expect("Invalid test path."))
            .await
            .expect("Cannot open the test database.");

        MappingRepository::new(&db)
    }

    fn mapping(osm_id: u64, tree_id: u64, version: u64) -> TreeMap {
        TreeMap {
            osm_id,
            tree_id,
            version,
            last_sync_at: 100,
            visible: true,
        }
    }

    #[tokio::test]
    async fn tag_rebuild_preserves_version_and_rebinds_tree() {
        let mapping_repo = setup("rebuild").await;

        mapping_repo
            .upsert(&mapping(10, 1, 5))
            .await
            .expect("Upsert failed.");

        mapping_repo
            .upsert_from_tag(2, 10)
            .await
            .expect("Tag rebuild failed.");

        let stored = mapping_repo
            .get_by_osm(10)
            .await
            .expect("Read failed.")
            .expect("Missing mapping.");

        assert_eq!(stored.tree_id, 2);
        assert_eq!(stored.version, 5);
        assert_eq!(stored.last_sync_at, 100);
    }

    #[tokio::test]
    async fn tag_rebuild_drops_the_old_node_for_the_same_tree() {
        let mapping_repo = setup("rebind").await;

        mapping_repo
            .upsert(&mapping(10, 1, 1))
            .await
            .expect("Upsert failed.");
        mapping_repo
            .upsert_from_tag(1, 20)
            .await
            .expect("Tag rebuild failed.");

        assert!(mapping_repo
            .get_by_osm(10)
            .await
            .expect("Read failed.")
            .is_none());
        assert_eq!(
            mapping_repo
                .get_by_tree(1)
                .await
                .expect("Read failed.")
                .expect("Missing mapping.")
                .osm_id,
            20
        );
    }

    #[tokio::test]
    async fn repoint_moves_the_node_to_the_target() {
        let mapping_repo = setup("repoint").await;

        mapping_repo
            .upsert(&mapping(10, 1, 3))
            .await
            .expect("Upsert failed.");

        assert!(mapping_repo.repoint(1, 2).await.expect("Repoint failed."));

        let stored = mapping_repo
            .get_by_tree(2)
            .await
            .expect("Read failed.")
            .expect("Missing mapping.");

        assert_eq!(stored.osm_id, 10);
        assert_eq!(stored.version, 3);
        assert!(mapping_repo
            .get_by_tree(1)
            .await
            .expect("Read failed.")
            .is_none());
    }

    #[tokio::test]
    async fn repoint_drops_the_source_when_the_target_already_has_a_node() {
        let mapping_repo = setup("collision").await;

        mapping_repo
            .upsert(&mapping(10, 1, 3))
            .await
            .expect("Upsert failed.");
        mapping_repo
            .upsert(&mapping(20, 2, 3))
            .await
            .expect("Upsert failed.");

        assert!(!mapping_repo.repoint(1, 2).await.expect("Repoint failed."));

        assert!(mapping_repo
            .get_by_osm(10)
            .await
            .expect("Read failed.")
            .is_none());
        assert!(mapping_repo
            .get_by_osm(20)
            .await
            .expect("Read failed.")
            .is_some());
    }
}
