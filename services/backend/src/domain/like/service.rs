use super::models::{Like, LikeEntity};
use super::repository::LikeRepository;
use crate::domain::tree::TreeRepository;
use crate::services::{Context, Injectable};
use crate::types::Result;
use crate::utils::get_timestamp;
use log::debug;
use std::sync::Arc;

pub struct LikeService {
    likes: Arc<LikeRepository>,
    trees: Arc<TreeRepository>,
}

impl LikeService {
    pub async fn get_user_likes(&self, user_id: u64) -> Result<Vec<Like>> {
        self.likes.find_by_user(user_id).await
    }

    pub async fn like(&self, entity_type: LikeEntity, entity_id: u64, user_id: u64) -> Result<()> {
        if self.has_like(entity_type, entity_id, user_id).await? {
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
        entity_type: LikeEntity,
        entity_id: u64,
        user_id: u64,
    ) -> Result<()> {
        if !self.has_like(entity_type, entity_id, user_id).await? {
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
        entity_type: LikeEntity,
        entity_id: u64,
        user_id: u64,
    ) -> Result<bool> {
        if let Some(like) = self.likes.get(entity_type, entity_id, user_id).await? {
            if like.state {
                return Ok(true);
            }
        }

        Ok(false)
    }
}

impl Injectable for LikeService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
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
                like_count: 0,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");

        (service, trees)
    }

    #[tokio::test]
    async fn test_like_and_unlike_tree_updates_like_count() {
        let (service, trees) = setup().await;

        assert!(!service
            .has_like(LikeEntity::Tree, 5, 1)
            .await
            .expect("Error checking like."));

        service
            .like(LikeEntity::Tree, 5, 1)
            .await
            .expect("Error liking tree.");

        assert!(service
            .has_like(LikeEntity::Tree, 5, 1)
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
            .like(LikeEntity::Tree, 5, 1)
            .await
            .expect("Error liking tree again.");
        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 1);

        service
            .unlike(LikeEntity::Tree, 5, 1)
            .await
            .expect("Error unliking tree.");
        assert!(!service
            .has_like(LikeEntity::Tree, 5, 1)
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
            .like(LikeEntity::User, 5, 1)
            .await
            .expect("Error liking user.");

        assert!(service
            .has_like(LikeEntity::User, 5, 1)
            .await
            .expect("Error checking user like."));

        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 0);

        service
            .unlike(LikeEntity::User, 5, 1)
            .await
            .expect("Error unliking user.");

        assert!(!service
            .has_like(LikeEntity::User, 5, 1)
            .await
            .expect("Error checking user like."));

        let tree = trees
            .get(5)
            .await
            .expect("Error getting tree.")
            .expect("Expected tree.");
        assert_eq!(tree.like_count, 0);
    }
}
