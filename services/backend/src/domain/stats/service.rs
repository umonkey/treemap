use super::schemas::*;
use crate::infra::database::{Database, Value};
use crate::services::*;
use crate::types::*;
use std::sync::Arc;

pub struct StatsService {
    db: Arc<Database>,
}

impl StatsService {
    pub async fn count_trees_by_state(&self, instance_id: u64) -> Result<Vec<StateStatsResponse>> {
        let rows = self
            .db
            .fetch_sql(
                "SELECT state, COUNT(1) AS cnt FROM trees WHERE instance_id = ?1 AND state IS NOT NULL AND state <> 'gone' AND state <> 'replaced' AND state <> 'stump' GROUP BY state ORDER BY cnt DESC",
                &[Value::from(instance_id as i64)],
            )
            .await?;

        let mut res = Vec::new();

        for row in rows {
            let state = row.require_string("state")?;
            let count = row.require_u64("cnt")?;
            res.push(StateStatsResponse { state, count });
        }

        Ok(res)
    }

    pub async fn get_top_streets(&self, instance_id: u64) -> Result<Vec<StreetStatsResponse>> {
        let rows = self
            .db
            .fetch_sql(
                "SELECT address, COUNT(1) AS cnt FROM trees WHERE instance_id = ?1 AND state <> 'gone' AND state <> 'replaced' AND state <> 'stump' AND address IS NOT NULL GROUP BY LOWER(address) ORDER BY cnt DESC, LOWER(address) LIMIT ?2",
                &[Value::from(instance_id as i64), Value::from(1000u64)],
            )
            .await?;

        let mut res = Vec::new();

        for row in rows {
            let address = row.require_string("address")?;
            let count = row.require_u64("cnt")?;
            res.push(StreetStatsResponse { address, count });
        }

        Ok(res)
    }
}

impl Injectable for StatsService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::AppState;
    use crate::services::ContextExt;
    use log::debug;

    async fn setup() -> StatsService {
        if env_logger::try_init().is_err() {
            debug!("env_logger already initialized.");
        };

        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        state
            .build::<StatsService>()
            .expect("Error creating StatsService")
    }

    #[tokio::test]
    async fn test_count_trees_by_state() {
        let service = setup().await;

        service
            .db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (1, 40.1, 44.1, 'Birch', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (2, 40.1, 44.1, 'Birch', 'gone', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (3, 40.1, 44.1, 'Birch', 'stump', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        let res = service
            .count_trees_by_state(1)
            .await
            .expect("Error getting stats.");

        assert_eq!(res.len(), 1);
        assert_eq!(res[0].state, "alive");
        assert_eq!(res[0].count, 1);
    }

    #[tokio::test]
    async fn test_get_top_streets() {
        let service = setup().await;

        service
            .db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, address, state, added_at, updated_at, updated_by, added_by) VALUES (1, 40.1, 44.1, 'Birch', 'Main St', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, address, state, added_at, updated_at, updated_by, added_by) VALUES (2, 40.1, 44.1, 'Birch', 'Main St', 'replaced', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, address, state, added_at, updated_at, updated_by, added_by) VALUES (3, 40.1, 44.1, 'Birch', 'Main St', 'stump', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        let res = service
            .get_top_streets(1)
            .await
            .expect("Error getting stats.");

        assert_eq!(res.len(), 1);
        assert_eq!(res[0].address, "Main St");
        assert_eq!(res[0].count, 1);
    }
}
