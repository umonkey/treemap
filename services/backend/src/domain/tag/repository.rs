//! Access to the `tags` table.

use super::models::Tag;
use super::MAX_TAGS_PER_TREE;
use crate::infra::database::{CountQuery, Database, DeleteQuery, SelectQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use std::collections::HashSet;
use std::sync::Arc;

const TABLE: &str = "tags";

pub struct TagRepository {
    db: Arc<Database>,
}

impl TagRepository {
    /// List the tags of an entity, ordered by key.
    pub async fn find_by_entity(&self, entity_type: &str, entity_id: u64) -> Result<Vec<Tag>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("entity_type", Value::from(entity_type))
            .with_condition("entity_id", Value::from(entity_id))
            .with_order("key");

        let records = self.db.get_records(query).await?;

        records.iter().map(Tag::from_attributes).collect()
    }

    /// List all tags with a given key for an entity type.
    pub async fn find_by_key(&self, entity_type: &str, key: &str) -> Result<Vec<Tag>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("entity_type", Value::from(entity_type))
            .with_condition("key", Value::from(key));

        let records = self.db.get_records(query).await?;

        records.iter().map(Tag::from_attributes).collect()
    }

    /// List `(entity_id, value)` pairs for an entity type and key, paged by ascending entity id.
    pub async fn find_entity_values(
        &self,
        entity_type: &str,
        key: &str,
        after: u64,
        limit: u64,
    ) -> Result<Vec<(u64, String)>> {
        let sql = "SELECT `entity_id`, `value` FROM `tags` WHERE `entity_type` = ? AND `key` = ? AND `entity_id` > ? ORDER BY `entity_id` LIMIT ?";

        let params = &[
            Value::from(entity_type),
            Value::from(key),
            Value::from(after),
            Value::from(limit),
        ];

        let rows = self.db.fetch_sql(sql, params).await?;

        rows.iter()
            .map(|row| Ok((row.require_u64("entity_id")?, row.require_string("value")?)))
            .collect()
    }

    /// List tree ids that have no tag for a key, paged by ascending tree id.
    pub async fn find_tree_ids_without_key(
        &self,
        key: &str,
        after: u64,
        limit: u64,
    ) -> Result<Vec<u64>> {
        let sql = "SELECT `id` FROM `trees` WHERE `id` > ? AND NOT EXISTS (SELECT 1 FROM `tags` tt WHERE tt.`entity_type` = 'tree' AND tt.`entity_id` = `trees`.`id` AND tt.`key` = ?) ORDER BY `id` LIMIT ?";
        let params = &[Value::from(after), Value::from(key), Value::from(limit)];

        let rows = self.db.fetch_sql(sql, params).await?;

        rows.iter().map(|row| row.require_u64("id")).collect()
    }

    pub async fn count(&self, entity_type: &str, entity_id: u64) -> Result<u64> {
        let query = CountQuery::new(TABLE)
            .with_condition("entity_type", Value::from(entity_type))
            .with_condition("entity_id", Value::from(entity_id));

        self.db.count(query).await
    }

    /// Insert a tag, or replace the value of an existing key. The original
    /// `instance_id`, `added_at`, and `added_by` are preserved on conflict.
    pub async fn upsert(&self, tag: &Tag) -> Result<()> {
        let sql = "INSERT INTO `tags` (`entity_type`, `entity_id`, `instance_id`, `key`, `value`, `added_at`, `added_by`) \
                   VALUES (?, ?, ?, ?, ?, ?, ?) \
                   ON CONFLICT(`entity_type`, `entity_id`, `key`) DO UPDATE SET `value` = excluded.`value`";

        self.db
            .execute_sql(
                sql,
                &[
                    Value::from(tag.entity_type.as_str()),
                    Value::from(tag.entity_id),
                    Value::from(tag.instance_id),
                    Value::from(tag.key.as_str()),
                    Value::from(tag.value.as_str()),
                    Value::from(tag.added_at),
                    Value::from(tag.added_by),
                ],
            )
            .await?;

        Ok(())
    }

    /// Delete a tag and return the number of affected rows.
    pub async fn delete(&self, entity_type: &str, entity_id: u64, key: &str) -> Result<u64> {
        let query = DeleteQuery::new(TABLE)
            .with_condition("entity_type", Value::from(entity_type))
            .with_condition("entity_id", Value::from(entity_id))
            .with_condition("key", Value::from(key));

        self.db.delete(query).await
    }

    /// Move every tag of `from_id` to `to_id` for `entity_type` and return the
    /// source tags that were dropped.
    ///
    /// A source tag is dropped when the target already has its key or the
    /// target has reached [`MAX_TAGS_PER_TREE`]. On a key collision the
    /// target's value is kept. The source rows are deleted at the end.
    pub async fn move_all(&self, entity_type: &str, from_id: u64, to_id: u64) -> Result<Vec<Tag>> {
        let source = self.find_by_entity(entity_type, from_id).await?;
        let target = self.find_by_entity(entity_type, to_id).await?;

        let mut keys: HashSet<String> = target.iter().map(|tag| tag.key.clone()).collect();
        let mut capacity = MAX_TAGS_PER_TREE.saturating_sub(target.len());
        let mut dropped = Vec::new();

        for mut tag in source {
            if keys.contains(&tag.key) || capacity == 0 {
                dropped.push(tag);
                continue;
            }

            tag.entity_id = to_id;
            self.upsert(&tag).await?;
            keys.insert(tag.key.clone());
            capacity -= 1;
        }

        self.db
            .execute_sql(
                "DELETE FROM `tags` WHERE `entity_type` = ? AND `entity_id` = ?",
                &[Value::from(entity_type), Value::from(from_id)],
            )
            .await?;

        Ok(dropped)
    }
}

impl Injectable for TagRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::super::ENTITY_TYPE_TREE;
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<TagRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<TagRepository>()
                .expect("Error creating tag repository."),
        )
    }

    fn make_tag(tree_id: u64, key: &str, value: &str, added_at: u64, added_by: u64) -> Tag {
        Tag {
            entity_type: ENTITY_TYPE_TREE.to_string(),
            entity_id: tree_id,
            instance_id: 1,
            key: key.to_string(),
            value: value.to_string(),
            added_at,
            added_by,
        }
    }

    async fn insert_tree(repo: &TagRepository, id: u64) {
        repo.db
            .execute_sql(
                "INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (?, 40.0, 44.0, 'Birch', 'alive', 0, 0, 1, 1)",
                &[Value::from(id)],
            )
            .await
            .expect("Error inserting a tree.");
    }

    #[tokio::test]
    async fn test_upsert_preserves_provenance() {
        let repo = setup().await;

        repo.upsert(&make_tag(1, "osm:id", "100", 100, 7))
            .await
            .expect("Error inserting tag.");

        let mut updated = make_tag(1, "osm:id", "200", 200, 9);
        updated.instance_id = 2;

        repo.upsert(&updated).await.expect("Error updating tag.");

        let tags = repo
            .find_by_entity(ENTITY_TYPE_TREE, 1)
            .await
            .expect("Error finding tags.");

        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].instance_id, 1);
        assert_eq!(tags[0].value, "200");
        assert_eq!(tags[0].added_at, 100);
        assert_eq!(tags[0].added_by, 7);
    }

    #[tokio::test]
    async fn test_find_by_entity_is_sorted() {
        let repo = setup().await;

        repo.upsert(&make_tag(1, "osm:z", "1", 1, 1))
            .await
            .expect("Error inserting tag.");

        repo.upsert(&make_tag(1, "osm:a", "2", 1, 1))
            .await
            .expect("Error inserting tag.");

        let tags = repo
            .find_by_entity(ENTITY_TYPE_TREE, 1)
            .await
            .expect("Error finding tags.");

        let keys: Vec<&str> = tags.iter().map(|tag| tag.key.as_str()).collect();

        assert_eq!(keys, vec!["osm:a", "osm:z"]);
    }

    #[tokio::test]
    async fn test_delete_is_idempotent() {
        let repo = setup().await;

        repo.upsert(&make_tag(1, "osm:id", "100", 1, 1))
            .await
            .expect("Error inserting tag.");

        assert_eq!(
            repo.delete(ENTITY_TYPE_TREE, 1, "osm:id")
                .await
                .expect("Error deleting tag."),
            1
        );
        assert_eq!(
            repo.delete(ENTITY_TYPE_TREE, 1, "osm:id")
                .await
                .expect("Error deleting tag."),
            0
        );
    }

    #[tokio::test]
    async fn test_find_entity_values_pages_by_entity_id() {
        let repo = setup().await;

        for id in 1..=3 {
            insert_tree(&repo, id).await;
        }

        for (id, value) in [(1, "100"), (2, "200"), (3, "300")] {
            repo.upsert(&make_tag(id, "osm:id", value, 1, 1))
                .await
                .expect("Error inserting tag.");
        }

        let first = repo
            .find_entity_values(ENTITY_TYPE_TREE, "osm:id", 0, 2)
            .await
            .expect("Error listing tag values.");

        assert_eq!(first, vec![(1, "100".to_string()), (2, "200".to_string())]);

        let second = repo
            .find_entity_values(ENTITY_TYPE_TREE, "osm:id", 2, 2)
            .await
            .expect("Error listing tag values.");

        assert_eq!(second, vec![(3, "300".to_string())]);
    }

    #[tokio::test]
    async fn test_find_tree_ids_without_key_excludes_tagged_trees() {
        let repo = setup().await;

        for id in 1..=4 {
            insert_tree(&repo, id).await;
        }

        repo.upsert(&make_tag(2, "osm:id", "200", 1, 1))
            .await
            .expect("Error inserting tag.");

        repo.upsert(&make_tag(4, "osm:id", "400", 1, 1))
            .await
            .expect("Error inserting tag.");

        let ids = repo
            .find_tree_ids_without_key("osm:id", 0, 10)
            .await
            .expect("Error listing untagged trees.");

        assert_eq!(ids, vec![1, 3]);
    }

    #[tokio::test]
    async fn test_move_all_keeps_target_value_on_collision() {
        let repo = setup().await;

        repo.upsert(&make_tag(10, "osm:id", "100", 1, 1))
            .await
            .expect("Error inserting tag.");

        repo.upsert(&make_tag(10, "osm:other", "1", 1, 1))
            .await
            .expect("Error inserting tag.");

        repo.upsert(&make_tag(11, "osm:id", "200", 1, 1))
            .await
            .expect("Error inserting tag.");

        let dropped = repo
            .move_all(ENTITY_TYPE_TREE, 10, 11)
            .await
            .expect("Error moving tags.");

        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].key, "osm:id");
        assert_eq!(dropped[0].value, "100");
        assert!(repo
            .find_by_entity(ENTITY_TYPE_TREE, 10)
            .await
            .expect("Error finding tags.")
            .is_empty());

        let target = repo
            .find_by_entity(ENTITY_TYPE_TREE, 11)
            .await
            .expect("Error finding tags.");

        assert_eq!(target.len(), 2);

        let id = target
            .iter()
            .find(|tag| tag.key == "osm:id")
            .expect("Missing osm:id tag.");

        assert_eq!(id.value, "200");
    }

    #[tokio::test]
    async fn test_move_all_respects_limit() {
        let repo = setup().await;

        for index in 0..MAX_TAGS_PER_TREE {
            repo.upsert(&make_tag(20, &format!("osm:{index}"), "1", 1, 1))
                .await
                .expect("Error inserting tag.");
        }

        repo.upsert(&make_tag(21, "osm:extra", "1", 1, 1))
            .await
            .expect("Error inserting tag.");

        let dropped = repo
            .move_all(ENTITY_TYPE_TREE, 21, 20)
            .await
            .expect("Error moving tags.");

        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].key, "osm:extra");
        assert_eq!(
            repo.count(ENTITY_TYPE_TREE, 20)
                .await
                .expect("Error counting tags."),
            MAX_TAGS_PER_TREE as u64
        );
    }
}
