//! Access to the `media` link table.

use super::models::{Media, MediaEntity};
use crate::infra::database::{Database, Value};
use crate::services::{Context, Injectable};
use crate::types::Result;
use crate::utils::unique_ids;
use std::sync::Arc;

pub struct MediaRepository {
    db: Arc<Database>,
}

impl MediaRepository {
    /// Insert a link row. Returns true when a new row was created.
    pub async fn add(&self, link: &Media) -> Result<bool> {
        let sql = "INSERT OR IGNORE INTO `media` (`id`, `entity_type`, `entity_id`, `file_id`, `sort_order`, `added_at`, `added_by`, `deleted_at`, `deleted_by`) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)";

        let params = [
            Value::from(link.id as i64),
            Value::from(link.entity_type.as_str()),
            Value::from(link.entity_id as i64),
            Value::from(link.file_id as i64),
            Value::from(link.sort_order as i64),
            Value::from(link.added_at as i64),
            Value::from(link.added_by as i64),
            Value::from(link.deleted_at),
            Value::from(link.deleted_by),
        ];

        let rows = self.db.execute_sql(sql, &params).await?;

        Ok(rows > 0)
    }

    pub async fn find_by_entity(
        &self,
        entity_type: MediaEntity,
        entity_id: u64,
    ) -> Result<Vec<Media>> {
        let sql = "SELECT * FROM `media` WHERE `entity_type` = ? AND `entity_id` = ? AND `deleted_at` IS NULL ORDER BY `sort_order` ASC, `added_at` DESC, `id` DESC";

        let records = self
            .db
            .fetch_sql(
                sql,
                &[
                    Value::from(entity_type.as_str()),
                    Value::from(entity_id as i64),
                ],
            )
            .await?;

        records.iter().map(Media::from_attributes).collect()
    }

    pub async fn find_all_by_entity_type(&self, entity_type: MediaEntity) -> Result<Vec<Media>> {
        let sql = "SELECT * FROM `media` WHERE `entity_type` = ? AND `deleted_at` IS NULL";

        let records = self
            .db
            .fetch_sql(sql, &[Value::from(entity_type.as_str())])
            .await?;

        records.iter().map(Media::from_attributes).collect()
    }

    pub async fn find_by_file(&self, file_id: u64) -> Result<Vec<Media>> {
        let sql = "SELECT * FROM `media` WHERE `file_id` = ? AND `deleted_at` IS NULL";

        let records = self
            .db
            .fetch_sql(sql, &[Value::from(file_id as i64)])
            .await?;

        records.iter().map(Media::from_attributes).collect()
    }

    /// Return the non-deleted links for a set of files, oldest first.
    ///
    /// Ordering by `added_at` and `id` makes the first row per file the
    /// earliest attachment, which is the one the recent-photos feed reports.
    pub async fn find_by_files(&self, file_ids: &[u64]) -> Result<Vec<Media>> {
        let ids = unique_ids(file_ids);

        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
        let sql = format!(
            "SELECT * FROM `media` WHERE `file_id` IN ({}) AND `deleted_at` IS NULL ORDER BY `file_id` ASC, `added_at` ASC, `id` ASC",
            placeholders.join(", ")
        );
        let params: Vec<Value> = ids.into_iter().map(|id| Value::from(id as i64)).collect();

        let records = self.db.fetch_sql(&sql, &params).await?;

        records.iter().map(Media::from_attributes).collect()
    }

    /// Move every link of `(entity_type, old_entity_id)` to `new_entity_id`.
    ///
    /// The `UNIQUE(entity_type, entity_id, file_id)` constraint is resolved by
    /// ignoring rows that would duplicate an existing link, then deleting
    /// whatever is left on the source entity. Soft-deleted links move too, which
    /// keeps the history attached to the surviving entity.
    pub async fn reassign_entity(
        &self,
        entity_type: MediaEntity,
        old_entity_id: u64,
        new_entity_id: u64,
    ) -> Result<()> {
        let sql = "UPDATE OR IGNORE `media` SET `entity_id` = ? WHERE `entity_type` = ? AND `entity_id` = ?";

        self.db
            .execute_sql(
                sql,
                &[
                    Value::from(new_entity_id as i64),
                    Value::from(entity_type.as_str()),
                    Value::from(old_entity_id as i64),
                ],
            )
            .await?;

        let sql = "DELETE FROM `media` WHERE `entity_type` = ? AND `entity_id` = ?";

        self.db
            .execute_sql(
                sql,
                &[
                    Value::from(entity_type.as_str()),
                    Value::from(old_entity_id as i64),
                ],
            )
            .await?;

        Ok(())
    }
}

impl Injectable for MediaRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<MediaRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<MediaRepository>()
                .expect("Error creating media repository."),
        )
    }

    fn link(
        id: u64,
        entity_type: MediaEntity,
        entity_id: u64,
        file_id: u64,
        added_at: u64,
    ) -> Media {
        Media {
            id,
            entity_type,
            entity_id,
            file_id,
            sort_order: 0,
            added_at,
            added_by: 7,
            deleted_at: None,
            deleted_by: None,
        }
    }

    #[tokio::test]
    async fn test_add_and_find() {
        let repo = setup().await;

        assert!(repo
            .add(&link(1, MediaEntity::Tree, 10, 20, 100))
            .await
            .expect("Error adding link."));

        let links = repo
            .find_by_entity(MediaEntity::Tree, 10)
            .await
            .expect("Error finding links.");
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].file_id, 20);
    }

    #[tokio::test]
    async fn test_add_is_idempotent() {
        let repo = setup().await;

        assert!(repo
            .add(&link(1, MediaEntity::Tree, 10, 20, 100))
            .await
            .expect("Error adding link."));
        assert!(!repo
            .add(&link(2, MediaEntity::Tree, 10, 20, 100))
            .await
            .expect("Error adding duplicate link."));

        let links = repo
            .find_by_entity(MediaEntity::Tree, 10)
            .await
            .expect("Error finding links.");
        assert_eq!(links.len(), 1);
    }

    #[tokio::test]
    async fn test_reassign_entity() {
        let repo = setup().await;

        assert!(repo
            .add(&link(1, MediaEntity::Tree, 10, 20, 100))
            .await
            .expect("Error adding link."));
        assert!(repo
            .add(&link(2, MediaEntity::Tree, 10, 30, 100))
            .await
            .expect("Error adding link."));

        repo.reassign_entity(MediaEntity::Tree, 10, 11)
            .await
            .expect("Error reassigning links.");

        let source = repo
            .find_by_entity(MediaEntity::Tree, 10)
            .await
            .expect("Error finding links.");
        assert!(source.is_empty());

        let target = repo
            .find_by_entity(MediaEntity::Tree, 11)
            .await
            .expect("Error finding links.");
        assert_eq!(target.len(), 2);
    }

    #[tokio::test]
    async fn test_reassign_entity_with_duplicate_file() {
        let repo = setup().await;

        // Both trees already link the same file.
        assert!(repo
            .add(&link(1, MediaEntity::Tree, 10, 20, 100))
            .await
            .expect("Error adding link."));
        assert!(repo
            .add(&link(2, MediaEntity::Tree, 11, 20, 100))
            .await
            .expect("Error adding link."));

        repo.reassign_entity(MediaEntity::Tree, 10, 11)
            .await
            .expect("Error reassigning links.");

        let source = repo
            .find_by_entity(MediaEntity::Tree, 10)
            .await
            .expect("Error finding links.");
        assert!(source.is_empty());

        let target = repo
            .find_by_entity(MediaEntity::Tree, 11)
            .await
            .expect("Error finding links.");
        assert_eq!(target.len(), 1);
        assert_eq!(target[0].file_id, 20);
    }

    #[tokio::test]
    async fn test_find_by_file() {
        let repo = setup().await;

        assert!(repo
            .add(&link(1, MediaEntity::Tree, 10, 20, 100))
            .await
            .expect("Error adding link."));
        assert!(repo
            .add(&link(2, MediaEntity::Tree, 11, 20, 100))
            .await
            .expect("Error adding link."));
        assert!(repo
            .add(&link(3, MediaEntity::Tree, 12, 30, 100))
            .await
            .expect("Error adding link."));

        let links = repo.find_by_file(20).await.expect("Error finding links.");
        assert_eq!(links.len(), 2);

        let entity_ids: Vec<u64> = links.iter().map(|item| item.entity_id).collect();
        assert!(entity_ids.contains(&10));
        assert!(entity_ids.contains(&11));

        let other = repo.find_by_file(30).await.expect("Error finding links.");
        assert_eq!(other.len(), 1);
        assert_eq!(other[0].entity_id, 12);
    }

    #[tokio::test]
    async fn test_find_by_files_orders_earliest_first_and_skips_deleted() {
        let repo = setup().await;

        repo.add(&link(1, MediaEntity::Tree, 10, 20, 300))
            .await
            .unwrap();
        repo.add(&link(2, MediaEntity::Tree, 11, 20, 100))
            .await
            .unwrap();
        repo.add(&link(3, MediaEntity::Alert, 30, 21, 200))
            .await
            .unwrap();

        let mut deleted = link(4, MediaEntity::Tree, 12, 21, 50);
        deleted.deleted_at = Some(60);
        repo.add(&deleted).await.unwrap();

        let links = repo.find_by_files(&[20, 21, 999]).await.unwrap();

        assert_eq!(links.len(), 3);
        assert_eq!(links[0].file_id, 20);
        assert_eq!(links[0].added_at, 100);
        assert_eq!(links[1].file_id, 20);
        assert_eq!(links[1].added_at, 300);
        assert_eq!(links[2].file_id, 21);
        assert_eq!(links[2].added_at, 200);
    }

    #[tokio::test]
    async fn test_find_by_water_source_orders_newest_first() {
        let repo = setup().await;

        repo.add(&link(1, MediaEntity::Water, 10, 20, 100))
            .await
            .unwrap();
        repo.add(&link(2, MediaEntity::Water, 10, 21, 300))
            .await
            .unwrap();
        repo.add(&link(3, MediaEntity::Water, 10, 22, 200))
            .await
            .unwrap();
        repo.add(&link(4, MediaEntity::Water, 11, 23, 400))
            .await
            .unwrap();

        let links = repo.find_by_entity(MediaEntity::Water, 10).await.unwrap();

        assert_eq!(links.len(), 3);
        let file_ids: Vec<u64> = links.iter().map(|link| link.file_id).collect();
        assert_eq!(file_ids, vec![21, 22, 20]);
    }

    #[tokio::test]
    async fn test_find_by_water_source_breaks_ties_by_id_desc() {
        let repo = setup().await;

        repo.add(&link(1, MediaEntity::Water, 10, 20, 100))
            .await
            .unwrap();
        repo.add(&link(2, MediaEntity::Water, 10, 21, 100))
            .await
            .unwrap();

        let links = repo.find_by_entity(MediaEntity::Water, 10).await.unwrap();

        let ids: Vec<u64> = links.iter().map(|link| link.id).collect();
        assert_eq!(ids, vec![2, 1]);
    }
}
