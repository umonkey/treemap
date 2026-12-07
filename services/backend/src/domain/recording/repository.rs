//! Access to the `recordings` table.

use super::models::Recording;
use crate::infra::database::{Database, InsertQuery};
#[cfg(test)]
use crate::infra::database::{SelectQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::Result;
use std::sync::Arc;

const TABLE: &str = "recordings";

pub struct RecordingRepository {
    db: Arc<Database>,
}

impl RecordingRepository {
    pub async fn add(&self, recording: &Recording) -> Result<()> {
        // `InsertQuery` backticks every column name, so the `text` column is
        // written safely even though it shares its name with a SQLite type.
        let query = InsertQuery::new(TABLE).with_values(recording.to_attributes());

        self.db.add_record(query).await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn get(&self, id: u64) -> Result<Option<Recording>> {
        let query = SelectQuery::new(TABLE).with_condition("id", Value::from(id as i64));

        match self.db.get_record(query).await? {
            Some(attributes) => Ok(Some(Recording::from_attributes(&attributes)?)),
            None => Ok(None),
        }
    }
}

impl Injectable for RecordingRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<RecordingRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<RecordingRepository>()
                .expect("Error creating recording repository."),
        )
    }

    #[tokio::test]
    async fn test_add_and_get() {
        let repo = setup().await;

        let recording = Recording {
            id: 1001,
            instance_id: 1,
            user_id: 2,
            entity_type: "tree".to_string(),
            entity_id: 3,
            added_at: 10,
            processed_at: Some(11),
            text: Some("Make it taller".to_string()),
            file_path: None,
        };

        repo.add(&recording).await.expect("Error adding recording.");

        let found = repo
            .get(1001)
            .await
            .expect("Error getting recording.")
            .expect("Recording must exist");

        assert_eq!(found.id, 1001);
        assert_eq!(found.entity_type, "tree");
        assert_eq!(found.text.as_deref(), Some("Make it taller"));
        assert_eq!(found.processed_at, Some(11));
        assert_eq!(found.file_path, None);
    }

    #[tokio::test]
    async fn test_get_missing() {
        let repo = setup().await;

        let found = repo.get(999_999).await.expect("Error getting recording.");

        assert!(found.is_none());
    }
}
