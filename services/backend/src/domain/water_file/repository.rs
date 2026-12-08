//! Access to the `water_source_files` link table.

use super::models::WaterFile;
use crate::infra::database::{Database, SelectQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use std::sync::Arc;

pub struct WaterFileRepository {
    db: Arc<Database>,
}

impl WaterFileRepository {
    pub async fn add(&self, link: &WaterFile) -> Result<bool> {
        let sql = "INSERT OR IGNORE INTO `water_source_files` (`id`, `water_source_id`, `file_id`, `added_at`, `added_by`) VALUES (?, ?, ?, ?, ?)";

        let params = [
            Value::from(link.id as i64),
            Value::from(link.water_source_id as i64),
            Value::from(link.file_id as i64),
            Value::from(link.added_at as i64),
            Value::from(link.added_by as i64),
        ];

        let rows = self.db.execute_sql(sql, &params).await?;

        Ok(rows > 0)
    }

    pub async fn find_by_water_source(&self, water_source_id: u64) -> Result<Vec<WaterFile>> {
        let query = SelectQuery::new("water_source_files")
            .with_condition("water_source_id", Value::from(water_source_id as i64))
            .with_order_desc("added_at")
            .with_order_desc("id");

        let records = self.db.get_records(query).await?;

        records.iter().map(WaterFile::from_attributes).collect()
    }
}

impl Injectable for WaterFileRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<WaterFileRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<WaterFileRepository>()
                .expect("Error creating water file repository."),
        )
    }

    fn link(id: u64, water_source_id: u64, file_id: u64, added_at: u64) -> WaterFile {
        WaterFile {
            id,
            water_source_id,
            file_id,
            added_at,
            added_by: 1,
        }
    }

    #[tokio::test]
    async fn test_find_by_water_source_orders_newest_first() {
        let repo = setup().await;

        repo.add(&link(1, 10, 20, 100)).await.unwrap();
        repo.add(&link(2, 10, 21, 300)).await.unwrap();
        repo.add(&link(3, 10, 22, 200)).await.unwrap();
        repo.add(&link(4, 11, 23, 400)).await.unwrap();

        let links = repo.find_by_water_source(10).await.unwrap();

        assert_eq!(links.len(), 3);
        let file_ids: Vec<u64> = links.iter().map(|link| link.file_id).collect();
        assert_eq!(file_ids, vec![21, 22, 20]);
    }

    #[tokio::test]
    async fn test_find_by_water_source_breaks_ties_by_id_desc() {
        let repo = setup().await;

        repo.add(&link(1, 10, 20, 100)).await.unwrap();
        repo.add(&link(2, 10, 21, 100)).await.unwrap();

        let links = repo.find_by_water_source(10).await.unwrap();

        let ids: Vec<u64> = links.iter().map(|link| link.id).collect();
        assert_eq!(ids, vec![2, 1]);
    }
}
