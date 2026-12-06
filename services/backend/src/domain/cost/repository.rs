//! Access to the `costs` table.

use super::models::Cost;
#[cfg(test)]
use crate::infra::database::SelectQuery;
use crate::infra::database::{Database, Value};
use crate::services::{Context, Injectable};
use crate::types::Result;
use crate::utils::{get_timestamp, get_unique_id};
use std::sync::Arc;

#[cfg(test)]
const TABLE: &str = "costs";

pub struct CostRepository {
    db: Arc<Database>,
}

impl CostRepository {
    /// Persist a new cost entry for an instance.
    pub async fn record(
        &self,
        instance_id: u64,
        cost_micro_usd: u64,
        reason: &str,
        entity_type: Option<&str>,
        entity_id: Option<u64>,
    ) -> Result<Cost> {
        let id = get_unique_id()?;
        let added_at = get_timestamp();

        let sql = "INSERT INTO `costs` (`id`, `instance_id`, `added_at`, `cost_micro_usd`, `reason`, `entity_type`, `entity_id`) VALUES (?, ?, ?, ?, ?, ?, ?)";

        self.db
            .execute_sql(
                sql,
                &[
                    Value::from(id),
                    Value::from(instance_id),
                    Value::from(added_at),
                    Value::from(cost_micro_usd),
                    Value::from(reason),
                    entity_type.map(Value::from).unwrap_or(Value::Null),
                    entity_id.map(Value::from).unwrap_or(Value::Null),
                ],
            )
            .await?;

        Ok(Cost {
            id,
            instance_id,
            added_at,
            cost_micro_usd,
            reason: reason.to_string(),
            entity_type: entity_type.map(str::to_string),
            entity_id,
        })
    }

    /// List all cost entries for an instance, ordered by `added_at`.
    #[cfg(test)]
    pub async fn list_by_instance(&self, instance_id: u64) -> Result<Vec<Cost>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("instance_id", Value::from(instance_id))
            .with_order("added_at");

        let records = self.db.get_records(query).await?;

        records.iter().map(Cost::from_attributes).collect()
    }
}

impl Injectable for CostRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{COST_ENTITY_FILE, COST_REASON_PHOTO_TAGGING};
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<CostRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<CostRepository>()
                .expect("Error creating cost repository."),
        )
    }

    #[tokio::test]
    async fn test_record_and_list_by_instance() {
        let repo = setup().await;

        let first = repo
            .record(
                101,
                250,
                COST_REASON_PHOTO_TAGGING,
                Some(COST_ENTITY_FILE),
                Some(42),
            )
            .await
            .expect("Error recording first cost.");

        let second = repo
            .record(101, 500, "storage", None, None)
            .await
            .expect("Error recording second cost.");

        let other = repo
            .record(
                202,
                100,
                COST_REASON_PHOTO_TAGGING,
                Some(COST_ENTITY_FILE),
                Some(99),
            )
            .await
            .expect("Error recording other instance cost.");

        assert_eq!(first.instance_id, 101);
        assert_eq!(first.cost_micro_usd, 250);
        assert_eq!(first.reason, COST_REASON_PHOTO_TAGGING);
        assert_eq!(first.entity_type.as_deref(), Some(COST_ENTITY_FILE));
        assert_eq!(first.entity_id, Some(42));

        assert_eq!(second.entity_type, None);
        assert_eq!(second.entity_id, None);

        let list_101 = repo
            .list_by_instance(101)
            .await
            .expect("Error listing costs for instance 101.");

        assert_eq!(list_101, vec![first, second]);

        let list_202 = repo
            .list_by_instance(202)
            .await
            .expect("Error listing costs for instance 202.");

        assert_eq!(list_202, vec![other]);

        let list_empty = repo
            .list_by_instance(999)
            .await
            .expect("Error listing costs for empty instance.");

        assert!(list_empty.is_empty());
    }
}
