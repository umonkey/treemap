//! Persisted intent for OSM writes that can succeed without the bot observing
//! the result.
//!
//! A node creation is the only non-idempotent operation. The changeset and the
//! intended node are written before the request, so a crash can be repaired by
//! downloading the changeset and matching created nodes by coordinates.

use crate::infra::database::BotDatabase;
use crate::infra::database::DbRow;
use libsql::Value;

const CHANGESETS: &str = "pending_changesets";
const NODES: &str = "pending_nodes";

#[derive(Clone, Debug)]
pub struct PendingChangeset {
    pub changeset_id: u64,
    pub comment: String,
    pub opened_at: u64,
}

#[derive(Clone, Debug)]
pub struct PendingNode {
    pub id: i64,
    pub tree_id: u64,
    pub lat: f64,
    pub lon: f64,
    pub osm_id: Option<u64>,
}

impl PendingChangeset {
    fn from_row(row: &DbRow) -> anyhow::Result<Self> {
        Ok(Self {
            changeset_id: row.integer("changeset_id")? as u64,
            comment: row.text("comment")?,
            opened_at: row.integer("opened_at")? as u64,
        })
    }
}

impl PendingNode {
    fn from_row(row: &DbRow) -> anyhow::Result<Self> {
        Ok(Self {
            id: row.integer("id")?,
            tree_id: row.integer("tree_id")? as u64,
            lat: row.real("lat")?,
            lon: row.real("lon")?,
            osm_id: row.optional_integer("osm_id")?.map(|value| value as u64),
        })
    }
}

#[derive(Clone)]
pub struct PendingRepository {
    db: BotDatabase,
}

impl PendingRepository {
    pub fn new(db: &BotDatabase) -> Self {
        Self { db: db.clone() }
    }

    pub async fn add_changeset(
        &self,
        changeset_id: u64,
        comment: &str,
        opened_at: u64,
    ) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!(
                    "INSERT INTO {CHANGESETS} (changeset_id, comment, opened_at, closed_at) \
                     VALUES (?, ?, ?, NULL) \
                     ON CONFLICT(changeset_id) DO UPDATE SET \
                      comment = excluded.comment, opened_at = excluded.opened_at, closed_at = NULL"
                ),
                vec![
                    Value::from(changeset_id as i64),
                    Value::from(comment),
                    Value::from(opened_at as i64),
                ],
            )
            .await?;

        Ok(())
    }

    pub async fn close_changeset(&self, changeset_id: u64, closed_at: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("UPDATE {CHANGESETS} SET closed_at = ? WHERE changeset_id = ?"),
                vec![
                    Value::from(closed_at as i64),
                    Value::from(changeset_id as i64),
                ],
            )
            .await?;

        Ok(())
    }

    pub async fn open_changesets(&self) -> anyhow::Result<Vec<PendingChangeset>> {
        let rows = self
            .db
            .fetch(
                &format!("SELECT * FROM {CHANGESETS} WHERE closed_at IS NULL ORDER BY opened_at"),
                vec![],
            )
            .await?;

        rows.iter().map(PendingChangeset::from_row).collect()
    }

    pub async fn add_node(
        &self,
        changeset_id: u64,
        tree_id: u64,
        lat: f64,
        lon: f64,
    ) -> anyhow::Result<i64> {
        self.db
            .insert(
                &format!(
                    "INSERT INTO {NODES} (changeset_id, tree_id, lat, lon, osm_id) \
                     VALUES (?, ?, ?, ?, NULL)"
                ),
                vec![
                    Value::from(changeset_id as i64),
                    Value::from(tree_id as i64),
                    Value::from(lat),
                    Value::from(lon),
                ],
            )
            .await
    }

    pub async fn set_node_osm_id(&self, id: i64, osm_id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("UPDATE {NODES} SET osm_id = ? WHERE id = ?"),
                vec![Value::from(osm_id as i64), Value::from(id)],
            )
            .await?;

        Ok(())
    }

    pub async fn delete_node(&self, id: i64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("DELETE FROM {NODES} WHERE id = ?"),
                vec![Value::from(id)],
            )
            .await?;

        Ok(())
    }

    pub async fn nodes_for_changeset(&self, changeset_id: u64) -> anyhow::Result<Vec<PendingNode>> {
        let rows = self
            .db
            .fetch(
                &format!("SELECT * FROM {NODES} WHERE changeset_id = ? ORDER BY id"),
                vec![Value::from(changeset_id as i64)],
            )
            .await?;

        rows.iter().map(PendingNode::from_row).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup() -> PendingRepository {
        let path =
            std::env::temp_dir().join(format!("osm-bot-pending-{}.sqlite", std::process::id()));

        let _ = std::fs::remove_file(&path);

        let db = BotDatabase::open(path.to_str().expect("Invalid test path."))
            .await
            .expect("Cannot open the test database.");

        PendingRepository::new(&db)
    }

    #[tokio::test]
    async fn tracks_open_changesets_and_intents() {
        let pending = setup().await;

        pending
            .add_changeset(100, "Adding new trees.", 10)
            .await
            .expect("Add changeset failed.");

        let intent = pending
            .add_node(100, 5, 40.123456789, 44.123456789)
            .await
            .expect("Add node failed.");

        pending
            .set_node_osm_id(intent, 999)
            .await
            .expect("Set node id failed.");

        let changesets = pending.open_changesets().await.expect("Read failed.");
        assert_eq!(changesets.len(), 1);
        assert_eq!(changesets[0].changeset_id, 100);

        let nodes = pending
            .nodes_for_changeset(100)
            .await
            .expect("Read failed.");
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].osm_id, Some(999));

        pending
            .close_changeset(100, 20)
            .await
            .expect("Close failed.");

        assert!(pending
            .open_changesets()
            .await
            .expect("Read failed.")
            .is_empty());
    }
}
