use super::models::{Like, LikeEntity};
use crate::infra::database::{Database, ReplaceQuery, SelectQuery, Value};
use crate::services::*;
use crate::types::Result;
use log::error;
use std::sync::Arc;

const TABLE: &str = "likes";

pub struct LikeRepository {
    db: Arc<Database>,
}

impl LikeRepository {
    pub async fn add(&self, rec: &Like) -> Result<()> {
        let query = ReplaceQuery::new(TABLE).with_values(rec.to_attributes());
        self.db.replace(query).await
    }

    pub async fn get(
        &self,
        entity_type: LikeEntity,
        entity_id: u64,
        user_id: u64,
    ) -> Result<Option<Like>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("entity_type", Value::from(entity_type.as_str()))
            .with_condition("entity_id", Value::from(entity_id as i64))
            .with_condition("user_id", Value::from(user_id as i64));
        self.query_single(query).await
    }

    pub async fn find_by_user(&self, user_id: u64) -> Result<Vec<Like>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("user_id", Value::from(user_id as i64))
            .with_condition("state", Value::from(1));
        self.query_multiple(query).await
    }

    pub async fn reassign_all(&self, old_tree_id: u64, new_tree_id: u64) -> Result<()> {
        let sql = format!(
            "INSERT OR REPLACE INTO `{TABLE}` (entity_type, entity_id, user_id, state, updated_at) \
             SELECT entity_type, ?, user_id, state, updated_at FROM `{TABLE}` WHERE entity_type = ? AND entity_id = ?"
        );
        self.db
            .execute_sql(
                &sql,
                &[
                    Value::from(new_tree_id as i64),
                    Value::from(LikeEntity::Tree.as_str()),
                    Value::from(old_tree_id as i64),
                ],
            )
            .await?;

        let sql_delete = format!("DELETE FROM `{TABLE}` WHERE entity_type = ? AND entity_id = ?");
        self.db
            .execute_sql(
                &sql_delete,
                &[
                    Value::from(LikeEntity::Tree.as_str()),
                    Value::from(old_tree_id as i64),
                ],
            )
            .await?;

        Ok(())
    }

    async fn query_single(&self, query: SelectQuery) -> Result<Option<Like>> {
        match self.db.get_record(query).await {
            Ok(Some(props)) => Ok(Some(Like::from_attributes(&props)?)),
            Ok(None) => Ok(None),
            Err(err) => {
                error!("Error reading a like: {err}");
                Err(err)
            }
        }
    }

    async fn query_multiple(&self, query: SelectQuery) -> Result<Vec<Like>> {
        let records = self.db.get_records(query).await?;

        records.iter().map(Like::from_attributes).collect()
    }
}

impl Injectable for LikeRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup() -> LikeRepository {
        let state = AppState::new().await.expect("Error creating app state.");
        state
            .database
            .execute_sql("DELETE FROM likes", &[])
            .await
            .expect("Error clearing likes.");
        state
            .build::<LikeRepository>()
            .expect("Error creating LikeRepository.")
    }

    #[tokio::test]
    async fn test_add_get_and_find_by_user() {
        let repo = setup().await;

        repo.add(&Like {
            entity_type: LikeEntity::Tree,
            entity_id: 10,
            user_id: 1,
            state: true,
            updated_at: 100,
        })
        .await
        .expect("Error adding tree like.");

        repo.add(&Like {
            entity_type: LikeEntity::User,
            entity_id: 10,
            user_id: 1,
            state: true,
            updated_at: 200,
        })
        .await
        .expect("Error adding user like.");

        let tree_like = repo
            .get(LikeEntity::Tree, 10, 1)
            .await
            .expect("Error getting tree like.")
            .expect("Expected tree like.");
        assert_eq!(tree_like.entity_type, LikeEntity::Tree);
        assert_eq!(tree_like.entity_id, 10);

        let user_like = repo
            .get(LikeEntity::User, 10, 1)
            .await
            .expect("Error getting user like.")
            .expect("Expected user like.");
        assert_eq!(user_like.entity_type, LikeEntity::User);
        assert_eq!(user_like.entity_id, 10);

        let all = repo
            .find_by_user(1)
            .await
            .expect("Error finding likes by user.");
        assert_eq!(all.len(), 2);
    }

    #[tokio::test]
    async fn test_reassign_all_only_moves_tree_likes() {
        let repo = setup().await;

        repo.add(&Like {
            entity_type: LikeEntity::Tree,
            entity_id: 10,
            user_id: 1,
            state: true,
            updated_at: 100,
        })
        .await
        .expect("Error adding tree like.");

        repo.add(&Like {
            entity_type: LikeEntity::User,
            entity_id: 10,
            user_id: 1,
            state: true,
            updated_at: 200,
        })
        .await
        .expect("Error adding user like.");

        repo.reassign_all(10, 20)
            .await
            .expect("Error reassigning likes.");

        assert!(repo
            .get(LikeEntity::Tree, 10, 1)
            .await
            .expect("Error querying old tree like.")
            .is_none());

        let moved = repo
            .get(LikeEntity::Tree, 20, 1)
            .await
            .expect("Error querying moved tree like.")
            .expect("Expected moved tree like.");
        assert_eq!(moved.entity_id, 20);

        let untouched_user = repo
            .get(LikeEntity::User, 10, 1)
            .await
            .expect("Error querying user like.")
            .expect("Expected user like to remain on entity_id 10.");
        assert_eq!(untouched_user.entity_type, LikeEntity::User);
        assert_eq!(untouched_user.entity_id, 10);
    }
}
