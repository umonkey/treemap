use super::models::{Like, LikeEntity};
use super::repository::LikeRepository;
use crate::domain::tree::TreeRepository;
use crate::infra::database::{Database, Value};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::get_timestamp;
use log::debug;
use std::sync::Arc;

pub struct LikeService {
    db: Arc<Database>,
    likes: Arc<LikeRepository>,
    trees: Arc<TreeRepository>,
}

impl LikeService {
    pub async fn get_user_likes(&self, user_id: u64) -> Result<Vec<Like>> {
        self.likes.find_by_user(user_id).await
    }

    pub async fn like(
        &self,
        instance_id: u64,
        entity_type: LikeEntity,
        entity_id: u64,
        user_id: u64,
    ) -> Result<()> {
        if self
            .has_like(instance_id, entity_type, entity_id, user_id)
            .await?
        {
            debug!(
                "Duplicate like for {} {entity_id} from user {user_id}.",
                entity_type.as_str()
            );
            return Ok(());
        }

        self.likes
            .add(&Like {
                entity_type,
                entity_id,
                user_id,
                state: true,
                updated_at: get_timestamp(),
            })
            .await?;

        if entity_type == LikeEntity::Tree {
            self.trees.increment_likes(entity_id, 1).await?;
        }

        Ok(())
    }

    pub async fn unlike(
        &self,
        instance_id: u64,
        entity_type: LikeEntity,
        entity_id: u64,
        user_id: u64,
    ) -> Result<()> {
        if !self
            .has_like(instance_id, entity_type, entity_id, user_id)
            .await?
        {
            debug!(
                "Duplicate unlike for {} {entity_id} from user {user_id}.",
                entity_type.as_str()
            );
            return Ok(());
        }

        self.likes
            .add(&Like {
                entity_type,
                entity_id,
                user_id,
                state: false,
                updated_at: get_timestamp(),
            })
            .await?;

        if entity_type == LikeEntity::Tree {
            self.trees.increment_likes(entity_id, -1).await?;
        }

        Ok(())
    }

    pub async fn has_like(
        &self,
        instance_id: u64,
        entity_type: LikeEntity,
        entity_id: u64,
        user_id: u64,
    ) -> Result<bool> {
        self.verify_entity_instance(entity_type, entity_id, instance_id)
            .await?;

        if let Some(like) = self.likes.get(entity_type, entity_id, user_id).await? {
            if like.state {
                return Ok(true);
            }
        }

        Ok(false)
    }

    async fn verify_entity_instance(
        &self,
        entity_type: LikeEntity,
        entity_id: u64,
        instance_id: u64,
    ) -> Result<()> {
        let (table, not_found) = match entity_type {
            LikeEntity::Tree => ("trees", Error::TreeNotFound),
            LikeEntity::Water => ("water_source", Error::WaterNotFound),
            LikeEntity::User => ("users", Error::UserNotFound),
            LikeEntity::Alert => ("chatbot_alerts", Error::AlertNotFound),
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

impl Injectable for LikeService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            db: ctx.database(),
            likes: Arc::new(ctx.build::<LikeRepository>()?),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tree::Tree;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> (LikeService, TreeRepository) {
        let state = AppState::new().await.expect("Error creating app state.");
        state
            .database
            .execute_sql("DELETE FROM likes", &[])
            .await
            .expect("Error clearing likes.");
        state
            .database
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        let service = state
            .build::<LikeService>()
            .expect("Error creating LikeService.");
        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");

        trees
            .add(&Tree {
                id: 5,
                instance_id: 1,
                like_count: 0,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO users (id, instance_id, email, name, picture) VALUES (5, 1, 'user5@example.com', 'User 5', '')",
                &[],
            )
            .await
            .expect("Error adding user.");

        (service, trees)
    }

    #[tokio::test]
    async fn test_like_and_unlike_tree_updates_like_count() {
        let (service, trees) = setup().await;

        assert!(!service
            .has_like(1, LikeEntity::Tree, 5, 1)
            .await
            .expect("Error checking like."));

        service
            .like(1, LikeEntity::Tree, 5, 1)
            .await
            .expect("Error liking tree.");

        assert!(service
            .has_like(1, LikeEntity::Tree, 5, 1)
            .await
            .expect("Error checking like."));

        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 1);

        // Duplicate like should not increment again.
        service
            .like(1, LikeEntity::Tree, 5, 1)
            .await
            .expect("Error liking tree again.");
        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 1);

        service
            .unlike(1, LikeEntity::Tree, 5, 1)
            .await
            .expect("Error unliking tree.");
        assert!(!service
            .has_like(1, LikeEntity::Tree, 5, 1)
            .await
            .expect("Error checking like."));

        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 0);
    }

    #[tokio::test]
    async fn test_like_and_unlike_user_does_not_touch_tree_like_count() {
        let (service, trees) = setup().await;

        service
            .like(1, LikeEntity::User, 5, 1)
            .await
            .expect("Error liking user.");

        assert!(service
            .has_like(1, LikeEntity::User, 5, 1)
            .await
            .expect("Error checking user like."));

        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 0);

        service
            .unlike(1, LikeEntity::User, 5, 1)
            .await
            .expect("Error unliking user.");

        assert!(!service
            .has_like(1, LikeEntity::User, 5, 1)
            .await
            .expect("Error checking user like."));

        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 0);
    }

    #[tokio::test]
    async fn test_like_rejects_cross_instance_entity() {
        let (service, _trees) = setup().await;

        let res = service.like(2, LikeEntity::Tree, 5, 1).await;
        assert!(matches!(res, Err(Error::TreeNotFound)));

        let res = service.has_like(2, LikeEntity::User, 5, 1).await;
        assert!(matches!(res, Err(Error::UserNotFound)));
    }

    #[tokio::test]
    async fn test_like_and_unlike_alert() {
        let state = AppState::new().await.expect("Error creating app state.");
        state
            .database
            .execute_sql("DELETE FROM likes", &[])
            .await
            .expect("Error clearing likes.");
        state
            .database
            .execute_sql("DELETE FROM chatbot_alerts", &[])
            .await
            .expect("Error clearing alerts.");
        state
            .database
            .execute_sql(
                "INSERT INTO chatbot_alerts (id, instance_id, created_at, created_by, status) VALUES (77, 1, 1000, 1, 'active')",
                &[],
            )
            .await
            .expect("Error adding alert.");

        let service = state
            .build::<LikeService>()
            .expect("Error creating LikeService.");

        assert!(!service
            .has_like(1, LikeEntity::Alert, 77, 1)
            .await
            .expect("Error checking alert like."));

        service
            .like(1, LikeEntity::Alert, 77, 1)
            .await
            .expect("Error liking alert.");
        assert!(service
            .has_like(1, LikeEntity::Alert, 77, 1)
            .await
            .expect("Error checking alert like."));

        service
            .unlike(1, LikeEntity::Alert, 77, 1)
            .await
            .expect("Error unliking alert.");
        assert!(!service
            .has_like(1, LikeEntity::Alert, 77, 1)
            .await
            .expect("Error checking alert like."));

        let err = service.like(2, LikeEntity::Alert, 77, 1).await;
        assert!(matches!(err, Err(Error::AlertNotFound)));
    }
}
