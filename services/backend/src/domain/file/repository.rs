//! Access to the `files` and `files_variants` tables.

use super::models::{File, FileDetails, FileKind, FileStatus, FileVariant};
use crate::infra::database::{Database, InsertQuery, SelectQuery, UpdateQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use std::sync::Arc;

const FILES: &str = "files";
const VARIANTS: &str = "files_variants";

pub struct FileRepository {
    db: Arc<Database>,
}

impl FileRepository {
    pub async fn get(&self, id: u64) -> Result<Option<File>> {
        let query = SelectQuery::new(FILES).with_condition("id", Value::from(id as i64));

        match self.db.get_record(query).await {
            Ok(Some(props)) => Ok(Some(File::from_attributes(&props)?)),
            Ok(None) => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub async fn find_by_user(
        &self,
        user_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<File>> {
        let rows = match cursor {
            Some((created_at, id)) => {
                let sql = format!(
                    "SELECT * FROM `{FILES}` WHERE created_by = ?1 AND deleted_at IS NULL AND is_visible = 1 AND status = ?2 AND (created_at < ?3 OR (created_at = ?3 AND id < ?4)) ORDER BY created_at DESC, id DESC LIMIT ?5"
                );
                let params = [
                    Value::from(user_id as i64),
                    Value::from(FileStatus::Ready.as_str()),
                    Value::from(created_at as i64),
                    Value::from(id as i64),
                    Value::from(limit as i64),
                ];

                self.db.fetch_sql(&sql, &params).await?
            }
            None => {
                let sql = format!(
                    "SELECT * FROM `{FILES}` WHERE created_by = ?1 AND deleted_at IS NULL AND is_visible = 1 AND status = ?2 ORDER BY created_at DESC, id DESC LIMIT ?3"
                );
                let params = [
                    Value::from(user_id as i64),
                    Value::from(FileStatus::Ready.as_str()),
                    Value::from(limit as i64),
                ];

                self.db.fetch_sql(&sql, &params).await?
            }
        };

        rows.iter().map(File::from_attributes).collect()
    }

    pub async fn find_recent(
        &self,
        instance_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<File>> {
        let rows = match cursor {
            Some((created_at, id)) => {
                let sql = format!(
                    "SELECT * FROM `{FILES}` WHERE instance_id = ?1 AND kind = ?2 AND deleted_at IS NULL AND is_visible = 1 AND status = ?3 AND (created_at < ?4 OR (created_at = ?4 AND id < ?5)) ORDER BY created_at DESC, id DESC LIMIT ?6"
                );
                let params = [
                    Value::from(instance_id as i64),
                    Value::from(FileKind::Photo.as_str()),
                    Value::from(FileStatus::Ready.as_str()),
                    Value::from(created_at as i64),
                    Value::from(id as i64),
                    Value::from(limit as i64),
                ];

                self.db.fetch_sql(&sql, &params).await?
            }
            None => {
                let sql = format!(
                    "SELECT * FROM `{FILES}` WHERE instance_id = ?1 AND kind = ?2 AND deleted_at IS NULL AND is_visible = 1 AND status = ?3 ORDER BY created_at DESC, id DESC LIMIT ?4"
                );
                let params = [
                    Value::from(instance_id as i64),
                    Value::from(FileKind::Photo.as_str()),
                    Value::from(FileStatus::Ready.as_str()),
                    Value::from(limit as i64),
                ];

                self.db.fetch_sql(&sql, &params).await?
            }
        };

        rows.iter().map(File::from_attributes).collect()
    }

    pub async fn get_details(&self, id: u64) -> Result<Option<FileDetails>> {
        let file = match self.get(id).await? {
            Some(file) => file,
            None => return Ok(None),
        };

        let variants = self.get_variants(id).await?;

        Ok(Some(FileDetails { file, variants }))
    }

    pub async fn add(&self, file: &File) -> Result<()> {
        let query = InsertQuery::new(FILES).with_values(file.to_attributes());
        self.db.add_record(query).await?;
        Ok(())
    }

    pub async fn update_status(
        &self,
        id: u64,
        status: FileStatus,
        ready_at: Option<u64>,
    ) -> Result<()> {
        let mut query = UpdateQuery::new(FILES)
            .with_condition("id", Value::from(id as i64))
            .with_value("status", Value::from(status.as_str()));

        if let Some(ready_at) = ready_at {
            query = query.with_value("ready_at", Value::from(ready_at as i64));
        }

        self.db.update(query).await?;

        Ok(())
    }

    pub async fn update_ai_tags(
        &self,
        id: u64,
        category: &str,
        tags_json: &str,
        description: &str,
        model: &str,
        tagged_at: u64,
    ) -> Result<()> {
        let query = UpdateQuery::new(FILES)
            .with_condition("id", Value::from(id as i64))
            .with_value("ai_category", Value::from(category))
            .with_value("ai_tags", Value::from(tags_json))
            .with_value("ai_description", Value::from(description))
            .with_value("ai_model", Value::from(model))
            .with_value("ai_tagged_at", Value::from(tagged_at as i64));

        self.db.update(query).await?;

        Ok(())
    }

    pub async fn find_untagged_photos(&self, limit: u64) -> Result<Vec<u64>> {
        let sql = format!(
            "SELECT f.id FROM `{FILES}` f INNER JOIN `{VARIANTS}` v ON v.file_id = f.id AND v.name = 'small' WHERE f.kind = ?1 AND f.status = ?2 AND f.deleted_at IS NULL AND f.ai_category IS NULL ORDER BY f.id DESC LIMIT ?3"
        );

        let params = [
            Value::from(FileKind::Photo.as_str()),
            Value::from(FileStatus::Ready.as_str()),
            Value::from(limit as i64),
        ];

        let rows = self.db.fetch_sql(&sql, &params).await?;

        rows.iter().map(|row| row.require_u64("id")).collect()
    }

    pub async fn mark_deleted(&self, id: u64, user_id: u64, timestamp: u64) -> Result<()> {
        let query = UpdateQuery::new(FILES)
            .with_condition("id", Value::from(id as i64))
            .with_value("deleted_at", Value::from(timestamp as i64))
            .with_value("deleted_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        Ok(())
    }

    pub async fn get_variants(&self, file_id: u64) -> Result<Vec<FileVariant>> {
        let query =
            SelectQuery::new(VARIANTS).with_condition("file_id", Value::from(file_id as i64));

        let records = self.db.get_records(query).await?;

        records.iter().map(FileVariant::from_attributes).collect()
    }

    pub async fn get_variant(&self, file_id: u64, name: &str) -> Result<Option<FileVariant>> {
        let query = SelectQuery::new(VARIANTS)
            .with_condition("file_id", Value::from(file_id as i64))
            .with_condition("name", Value::from(name));

        match self.db.get_record(query).await {
            Ok(Some(props)) => Ok(Some(FileVariant::from_attributes(&props)?)),
            Ok(None) => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub async fn add_variant(&self, variant: &FileVariant) -> Result<()> {
        let sql = "INSERT OR IGNORE INTO `files_variants` (`file_id`, `name`, `key`, `mime_type`, `size_bytes`, `width`, `height`, `created_at`) VALUES (?, ?, ?, ?, ?, ?, ?, ?)";

        let params = [
            Value::from(variant.file_id as i64),
            Value::from(variant.name.clone()),
            Value::from(variant.key.clone()),
            Value::from(variant.mime_type.clone()),
            Value::from(variant.size_bytes as i64),
            Value::from(variant.width.map(|value| value as i64)),
            Value::from(variant.height.map(|value| value as i64)),
            Value::from(variant.created_at as i64),
        ];

        self.db.execute_sql(sql, &params).await?;

        Ok(())
    }

    pub async fn update_variant_dimensions(
        &self,
        file_id: u64,
        name: &str,
        width: u32,
        height: u32,
    ) -> Result<()> {
        let sql = "UPDATE `files_variants` SET `width` = ?, `height` = ? WHERE `file_id` = ? AND `name` = ?";

        let params = [
            Value::from(width as i64),
            Value::from(height as i64),
            Value::from(file_id as i64),
            Value::from(name),
        ];

        self.db.execute_sql(sql, &params).await?;

        Ok(())
    }
}

impl Injectable for FileRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::file::{FileKind, FileStatus};
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<FileRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<FileRepository>()
                .expect("Error creating file repository."),
        )
    }

    fn file(id: u64) -> File {
        File {
            id,
            kind: FileKind::Photo,
            status: FileStatus::Pending,
            is_visible: true,
            created_at: 100,
            created_by: 7,
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn test_add_and_get() {
        let repo = setup().await;

        repo.add(&file(1)).await.expect("Error adding file.");

        let res = repo.get(1).await.expect("Error getting file.").unwrap();
        assert_eq!(res.kind, FileKind::Photo);
        assert_eq!(res.status, FileStatus::Pending);
        assert!(res.is_visible);
    }

    #[tokio::test]
    async fn test_update_status() {
        let repo = setup().await;

        repo.add(&file(1)).await.expect("Error adding file.");
        repo.update_status(1, FileStatus::Ready, Some(200))
            .await
            .expect("Error updating status.");

        let res = repo.get(1).await.expect("Error getting file.").unwrap();
        assert_eq!(res.status, FileStatus::Ready);
        assert_eq!(res.ready_at, Some(200));
    }

    #[tokio::test]
    async fn test_variants() {
        let repo = setup().await;

        repo.add(&file(1)).await.expect("Error adding file.");

        repo.add_variant(&FileVariant {
            file_id: 1,
            name: "small".to_string(),
            key: "files/1/small.jpg".to_string(),
            mime_type: "image/jpeg".to_string(),
            size_bytes: 10,
            width: Some(100),
            height: Some(50),
            created_at: 100,
        })
        .await
        .expect("Error adding variant.");

        let variant = repo
            .get_variant(1, "small")
            .await
            .expect("Error getting variant.")
            .unwrap();

        assert_eq!(variant.key, "files/1/small.jpg");
        assert_eq!(variant.width, Some(100));
    }

    #[tokio::test]
    async fn test_find_by_user_paginates_and_filters() {
        let repo = setup().await;

        let ready = |id: u64, created_at: u64, created_by: u64| File {
            id,
            kind: FileKind::Photo,
            status: FileStatus::Ready,
            is_visible: true,
            created_at,
            created_by,
            ..Default::default()
        };

        repo.add(&ready(1, 100, 7)).await.unwrap();
        repo.add(&ready(2, 200, 7)).await.unwrap();
        repo.add(&ready(3, 200, 7)).await.unwrap();
        repo.add(&ready(4, 300, 8)).await.unwrap();
        repo.add(&file(5)).await.unwrap();

        let mut hidden = ready(6, 400, 7);
        hidden.is_visible = false;
        repo.add(&hidden).await.unwrap();

        let mut deleted = ready(7, 500, 7);
        deleted.deleted_at = Some(501);
        repo.add(&deleted).await.unwrap();

        let first = repo.find_by_user(7, None, 2).await.unwrap();
        let first_ids: Vec<u64> = first.iter().map(|f| f.id).collect();
        assert_eq!(first_ids, vec![3, 2]);

        let last = first.last().unwrap();
        let second = repo
            .find_by_user(7, Some((last.created_at, last.id)), 2)
            .await
            .unwrap();
        let second_ids: Vec<u64> = second.iter().map(|f| f.id).collect();
        assert_eq!(second_ids, vec![1]);
    }

    #[tokio::test]
    async fn test_update_ai_tags() {
        let repo = setup().await;

        repo.add(&file(1)).await.expect("Error adding file.");

        repo.update_ai_tags(
            1,
            "whole_tree",
            r#"["street_tree","summer"]"#,
            "A mature street tree.",
            "deepseek/deepseek-v4.1-flash-1017",
            300,
        )
        .await
        .expect("Error updating AI tags.");

        let res = repo.get(1).await.expect("Error getting file.").unwrap();
        assert_eq!(res.ai_category.as_deref(), Some("whole_tree"));
        assert_eq!(res.ai_tags.as_deref(), Some(r#"["street_tree","summer"]"#));
        assert_eq!(res.ai_description.as_deref(), Some("A mature street tree."));
        assert_eq!(
            res.ai_model.as_deref(),
            Some("deepseek/deepseek-v4.1-flash-1017")
        );
        assert_eq!(res.ai_tagged_at, Some(300));
    }

    #[tokio::test]
    async fn test_find_untagged_photos() {
        let repo = setup().await;

        let ready_photo = |id: u64| File {
            id,
            kind: FileKind::Photo,
            status: FileStatus::Ready,
            is_visible: true,
            created_at: 100,
            created_by: 7,
            ..Default::default()
        };

        let small_variant = |file_id: u64, name: &str| FileVariant {
            file_id,
            name: name.to_string(),
            key: format!("files/{file_id}/{name}.jpg"),
            mime_type: "image/jpeg".to_string(),
            size_bytes: 10,
            width: Some(100),
            height: Some(50),
            created_at: 100,
        };

        for id in [1, 2, 3] {
            repo.add(&ready_photo(id)).await.unwrap();
            repo.add_variant(&small_variant(id, "small")).await.unwrap();
        }

        let mut tagged = ready_photo(4);
        tagged.ai_category = Some("bark".to_string());
        repo.add(&tagged).await.unwrap();
        repo.add_variant(&small_variant(4, "small")).await.unwrap();

        repo.add(&file(5)).await.unwrap();

        let mut deleted = ready_photo(6);
        deleted.deleted_at = Some(200);
        repo.add(&deleted).await.unwrap();
        repo.add_variant(&small_variant(6, "small")).await.unwrap();

        let mut video = ready_photo(7);
        video.kind = FileKind::Video;
        repo.add(&video).await.unwrap();
        repo.add_variant(&small_variant(7, "small")).await.unwrap();

        repo.add(&ready_photo(8)).await.unwrap();

        repo.add(&ready_photo(9)).await.unwrap();
        repo.add_variant(&small_variant(9, "large")).await.unwrap();

        let ids = repo.find_untagged_photos(2).await.unwrap();
        assert_eq!(ids, vec![3, 2]);

        let all_ids = repo.find_untagged_photos(10).await.unwrap();
        assert_eq!(all_ids, vec![3, 2, 1]);
    }
}
