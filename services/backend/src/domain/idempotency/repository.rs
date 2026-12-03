//! Access to the `idempotency_keys` table.

use super::models::IdempotencyRecord;
use crate::infra::database::{Database, InsertQuery, SelectQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::Result;
use std::sync::Arc;

const TABLE: &str = "idempotency_keys";

pub struct IdempotencyRepository {
    db: Arc<Database>,
}

impl IdempotencyRepository {
    pub async fn find(&self, user_id: u64, key: &str) -> Result<Option<IdempotencyRecord>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("user_id", Value::from(user_id))
            .with_condition("key", Value::from(key));

        self.db
            .get_record(query)
            .await?
            .map(|attributes| IdempotencyRecord::from_attributes(&attributes))
            .transpose()
    }

    pub async fn insert(&self, record: &IdempotencyRecord) -> Result<()> {
        let query = InsertQuery::new(TABLE).with_values(record.to_attributes());

        self.db.add_record(query).await
    }
}

impl Injectable for IdempotencyRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<IdempotencyRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<IdempotencyRepository>()
                .expect("Error creating the idempotency repository."),
        )
    }

    fn make_record(user_id: u64, key: &str) -> IdempotencyRecord {
        IdempotencyRecord {
            user_id,
            key: key.to_string(),
            request_hash: "hash".to_string(),
            response_status: 200,
            response_body: r#"{"trees":[]}"#.to_string(),
            created_at: 1,
        }
    }

    #[tokio::test]
    async fn test_insert_then_find() {
        let repo = setup().await;

        repo.insert(&make_record(7, "create:1"))
            .await
            .expect("Error inserting the record.");

        let record = repo
            .find(7, "create:1")
            .await
            .expect("Error finding the record.")
            .expect("Missing the record.");

        assert_eq!(record.user_id, 7);
        assert_eq!(record.request_hash, "hash");
        assert_eq!(record.response_status, 200);
        assert_eq!(record.response_body, r#"{"trees":[]}"#);
    }

    #[tokio::test]
    async fn test_find_is_scoped_to_user() {
        let repo = setup().await;

        repo.insert(&make_record(7, "create:1"))
            .await
            .expect("Error inserting the record.");

        assert!(repo
            .find(8, "create:1")
            .await
            .expect("Error finding the record.")
            .is_none());
    }
}
