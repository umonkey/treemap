//! Tag validation and the tree-existence check.

use super::models::Tag;
use super::repository::TagRepository;
use super::{ENTITY_TYPE_TREE, MAX_TAGS_PER_TREE};
use crate::domain::tree::{Tree, TreeRepository};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::get_timestamp;
use regex::Regex;
use std::sync::{Arc, LazyLock};

static KEY_PATTERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^[a-z0-9_]+(:[a-z0-9_]+)+$").expect("valid tag key regex"));

pub struct TreeTagService {
    tags: Arc<TagRepository>,
    trees: Arc<TreeRepository>,
}

impl TreeTagService {
    #[cfg(test)]
    pub async fn list(&self, tree_id: u64) -> Result<Vec<Tag>> {
        self.ensure_tree(tree_id).await?;

        self.tags.find_by_entity(ENTITY_TYPE_TREE, tree_id).await
    }

    /// List `(tree_id, value)` pairs for a key, paged by tree id.
    pub async fn list_values(
        &self,
        key: &str,
        after: u64,
        limit: u64,
    ) -> Result<Vec<(u64, String)>> {
        Self::validate_key(key)?;

        self.tags
            .find_entity_values(ENTITY_TYPE_TREE, key, after, limit)
            .await
    }

    /// List the ids of trees without a tag for a key, paged by tree id.
    pub async fn list_untagged(&self, key: &str, after: u64, limit: u64) -> Result<Vec<u64>> {
        Self::validate_key(key)?;

        self.tags.find_tree_ids_without_key(key, after, limit).await
    }

    /// Insert or overwrite a tag, preserving the provenance of an existing key.
    pub async fn set(&self, tree_id: u64, key: &str, value: &str, user_id: u64) -> Result<Tag> {
        Self::validate_key(key)?;
        Self::validate_value(value)?;

        let tree = self.ensure_tree(tree_id).await?;

        let existing = self
            .tags
            .find_by_entity(ENTITY_TYPE_TREE, tree_id)
            .await?
            .into_iter()
            .find(|tag| tag.key == key);

        if existing.is_none()
            && self.tags.count(ENTITY_TYPE_TREE, tree_id).await? >= MAX_TAGS_PER_TREE as u64
        {
            return Err(Error::BadRequestMessage(format!(
                "A tree can have at most {MAX_TAGS_PER_TREE} tags."
            )));
        }

        let tag = Tag {
            entity_type: ENTITY_TYPE_TREE.to_string(),
            entity_id: tree_id,
            instance_id: tree.instance_id,
            key: key.to_string(),
            value: value.to_string(),
            added_at: existing
                .as_ref()
                .map_or_else(get_timestamp, |tag| tag.added_at),
            added_by: existing.as_ref().map_or(user_id, |tag| tag.added_by),
        };

        self.tags.upsert(&tag).await?;

        Ok(tag)
    }

    /// Delete a tag. Deleting an absent tag is not an error.
    pub async fn remove(&self, tree_id: u64, key: &str) -> Result<()> {
        Self::validate_key(key)?;

        self.ensure_tree(tree_id).await?;

        self.tags.delete(ENTITY_TYPE_TREE, tree_id, key).await?;

        Ok(())
    }

    async fn ensure_tree(&self, tree_id: u64) -> Result<Tree> {
        self.trees.get(tree_id).await?.ok_or(Error::TreeNotFound)
    }

    fn validate_key(key: &str) -> Result<()> {
        if !KEY_PATTERN.is_match(key) || key.len() > 64 {
            return Err(Error::BadRequestMessage(
                "Invalid key: a tag key must match ^[a-z0-9_]+(:[a-z0-9_]+)+$ and be at most 64 characters."
                    .into(),
            ));
        }

        Ok(())
    }

    fn validate_value(value: &str) -> Result<()> {
        if value.is_empty() || value.len() > 255 || value.chars().any(char::is_control) {
            return Err(Error::BadRequestMessage(
                "Invalid value: a tag value must be 1 to 255 bytes and contain no control characters."
                    .into(),
            ));
        }

        Ok(())
    }
}

impl Injectable for TreeTagService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            tags: Arc::new(ctx.build::<TagRepository>()?),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> (AppState, Arc<TreeTagService>) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        state
            .database()
            .execute_sql(
                "INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (1, 40.1, 44.1, 'Birch', 'alive', 0, 0, 1, 1)",
                &[],
            )
            .await
            .expect("Error inserting a tree.");

        let service = Arc::new(
            state
                .build::<TreeTagService>()
                .expect("Error creating TreeTagService"),
        );

        (state, service)
    }

    #[tokio::test]
    async fn test_set_and_list() {
        let (_state, service) = setup().await;

        let created = service
            .set(1, "osm:id", "12345", 7)
            .await
            .expect("Error setting tag.");

        assert_eq!(created.instance_id, 1);

        let tags = service.list(1).await.expect("Error listing tags.");

        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].instance_id, 1);
        assert_eq!(tags[0].key, "osm:id");
        assert_eq!(tags[0].value, "12345");
        assert_eq!(tags[0].added_by, 7);
    }

    #[tokio::test]
    async fn test_set_rejects_uppercase_key() {
        let (_state, service) = setup().await;

        let result = service.set(1, "OSM:id", "1", 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    #[tokio::test]
    async fn test_set_rejects_key_without_namespace() {
        let (_state, service) = setup().await;

        let result = service.set(1, "notes", "1", 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    #[tokio::test]
    async fn test_set_rejects_long_key() {
        let (_state, service) = setup().await;

        let key = format!("osm:{}", "a".repeat(61));
        let result = service.set(1, &key, "1", 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    #[tokio::test]
    async fn test_set_rejects_empty_value() {
        let (_state, service) = setup().await;

        let result = service.set(1, "osm:id", "", 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    #[tokio::test]
    async fn test_set_rejects_control_character() {
        let (_state, service) = setup().await;

        let result = service.set(1, "osm:id", "a\nb", 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    #[tokio::test]
    async fn test_set_rejects_long_value() {
        let (_state, service) = setup().await;

        let value = "a".repeat(256);
        let result = service.set(1, "osm:id", &value, 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    async fn fill_tree(service: &TreeTagService) {
        for index in 0..MAX_TAGS_PER_TREE {
            service
                .set(1, &format!("osm:key{index}"), "1", 7)
                .await
                .expect("Error setting tag.");
        }
    }

    #[tokio::test]
    async fn test_set_rejects_tag_over_limit() {
        let (_state, service) = setup().await;

        fill_tree(&service).await;

        let result = service.set(1, "osm:extra", "1", 7).await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }

    #[tokio::test]
    async fn test_set_allows_overwrite_at_limit() {
        let (_state, service) = setup().await;

        fill_tree(&service).await;

        service
            .set(1, "osm:key0", "2", 9)
            .await
            .expect("Error overwriting tag.");

        let tags = service.list(1).await.expect("Error listing tags.");
        let tag = tags
            .iter()
            .find(|tag| tag.key == "osm:key0")
            .expect("Missing overwritten tag.");

        assert_eq!(tag.value, "2");
        assert_eq!(tag.added_by, 7);
    }

    #[tokio::test]
    async fn test_unknown_tree_returns_not_found() {
        let (_state, service) = setup().await;

        let result = service.list(999).await;

        assert!(matches!(result, Err(Error::TreeNotFound)));
    }

    #[tokio::test]
    async fn test_remove_is_idempotent() {
        let (_state, service) = setup().await;

        service
            .set(1, "osm:id", "12345", 7)
            .await
            .expect("Error setting tag.");

        service
            .remove(1, "osm:id")
            .await
            .expect("Error removing tag.");

        service
            .remove(1, "osm:id")
            .await
            .expect("Error removing absent tag.");

        let tags = service.list(1).await.expect("Error listing tags.");

        assert!(tags.is_empty());
    }
}
