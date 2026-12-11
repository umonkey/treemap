use super::repository::CommentRepository;
use crate::domain::comment::{Comment, CommentEntity};
use crate::domain::tree::TreeRepository;
use crate::domain::user::UserRepository;
use crate::infra::database::{Database, Value};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::{get_timestamp, get_unique_id};
use log::info;
use std::sync::Arc;

pub struct CommentService {
    db: Arc<Database>,
    comments: Arc<CommentRepository>,
    trees: Arc<TreeRepository>,
    users: Arc<UserRepository>,
}

impl CommentService {
    pub async fn get_comments(
        &self,
        instance_id: u64,
        entity_type: CommentEntity,
        entity_id: u64,
    ) -> Result<Vec<Comment>> {
        self.verify_entity_instance(entity_type, entity_id, instance_id)
            .await?;

        self.comments.find_by_entity(entity_type, entity_id).await
    }

    pub async fn add_comment(
        &self,
        instance_id: u64,
        entity_type: CommentEntity,
        entity_id: u64,
        user_id: Option<u64>,
        message: &str,
    ) -> Result<Comment> {
        self.verify_entity_instance(entity_type, entity_id, instance_id)
            .await?;

        let id = get_unique_id()?;
        let now = get_timestamp();

        let comment = Comment {
            id,
            instance_id,
            entity_type,
            entity_id,
            added_at: now,
            added_by: user_id,
            message: message.to_string(),
        };

        self.comments.add(&comment).await?;

        if let Some(user_id) = user_id {
            self.users.increment_comment_count(user_id).await?;
        }

        if matches!(entity_type, CommentEntity::Tree) {
            let comments = self
                .comments
                .count_by_entity(entity_type, entity_id)
                .await?;
            self.trees.update_comment_count(entity_id, comments).await?;
        }

        info!(
            "Comment {id} added to {} {entity_id} by {user_id:?}",
            entity_type.as_str()
        );

        Ok(comment)
    }

    pub async fn get_new(&self, instance_id: u64, limit: u64) -> Result<Vec<Comment>> {
        self.comments.find_recent(instance_id, limit).await
    }

    pub async fn get_by_author(
        &self,
        author_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<Comment>> {
        self.comments.find_by_author(author_id, cursor, limit).await
    }

    async fn verify_entity_instance(
        &self,
        entity_type: CommentEntity,
        entity_id: u64,
        instance_id: u64,
    ) -> Result<()> {
        let (table, not_found) = match entity_type {
            CommentEntity::Tree => ("trees", Error::TreeNotFound),
            CommentEntity::Water => ("water_source", Error::WaterNotFound),
            CommentEntity::Panorama => ("panoramas", Error::PanoramaNotFound),
            CommentEntity::Alert => ("chatbot_alerts", Error::AlertNotFound),
        };

        let sql = format!("SELECT instance_id FROM `{table}` WHERE id = ?");
        let rows = self
            .db
            .fetch_sql(&sql, &[Value::from(entity_id as i64)])
            .await?;

        let Some(row) = rows.first() else {
            return Err(not_found);
        };

        if row.require_u64("instance_id")? != instance_id {
            return Err(not_found);
        }

        Ok(())
    }
}

impl Injectable for CommentService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            db: ctx.database(),
            comments: Arc::new(ctx.build::<CommentRepository>()?),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            users: Arc::new(ctx.build::<UserRepository>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::water::{AddWaterRequest, WaterService};
    use crate::services::AppState;
    use crate::services::ContextExt;

    #[tokio::test]
    async fn test_verify_water_entity_instance() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let comments = state
            .build::<CommentService>()
            .expect("Error building comment service.");
        let water = state
            .build::<WaterService>()
            .expect("Error building water service.");

        let source = water
            .add_source(AddWaterRequest {
                instance_id: 1,
                lat: 40.0,
                lon: 44.0,
                user_id: 1,
            })
            .await
            .expect("Error adding water source.");

        let found = comments
            .get_comments(1, CommentEntity::Water, source.id)
            .await
            .expect("Error getting water comments.");
        assert!(found.is_empty());

        let err = comments
            .get_comments(2, CommentEntity::Water, source.id)
            .await;
        assert!(matches!(err, Err(Error::WaterNotFound)));
    }

    #[tokio::test]
    async fn test_alert_comments_and_instance_check() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO chatbot_alerts (id, instance_id, created_at, created_by, status) VALUES (88, 1, 1000, 1, 'active')",
                &[],
            )
            .await
            .expect("Error inserting alert.");

        let comments = state
            .build::<CommentService>()
            .expect("Error building comment service.");

        let added = comments
            .add_comment(1, CommentEntity::Alert, 88, Some(1), "Looks dry")
            .await
            .expect("Error adding alert comment.");
        assert_eq!(added.entity_type, CommentEntity::Alert);
        assert_eq!(added.entity_id, 88);

        let found = comments
            .get_comments(1, CommentEntity::Alert, 88)
            .await
            .expect("Error getting alert comments.");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].message, "Looks dry");

        let recent = comments
            .get_new(1, 10)
            .await
            .expect("Error getting recent comments.");
        assert!(recent.iter().any(|c| c.id == added.id));

        let err = comments.get_comments(2, CommentEntity::Alert, 88).await;
        assert!(matches!(err, Err(Error::AlertNotFound)));
    }
}
