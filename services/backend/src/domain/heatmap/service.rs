//! Return the heatmap data for the journal events.

use super::schemas::*;
use crate::infra::database::{Database, Value};
use crate::services::*;
use crate::types::*;
use crate::utils::get_timestamp;
use chrono::DateTime;
use std::collections::HashMap;
use std::sync::Arc;

pub struct HeatmapService {
    db: Arc<Database>,
}

impl HeatmapService {
    /// Counts one journal entry per event, across every entity kind and action.
    pub async fn get_total(&self, instance_id: u64) -> Result<Vec<HeatmapItem>> {
        let (after, before) = Self::get_dates();

        let rows = self
            .db
            .fetch_sql(
                "SELECT DATE(occurred_at, 'unixepoch') AS date, COUNT(1) AS count FROM journal_entries WHERE instance_id = ?1 AND occurred_at >= ?2 AND occurred_at < ?3 GROUP BY date ORDER BY date",
                &[
                    Value::from(instance_id as i64),
                    Value::from(after),
                    Value::from(before),
                ],
            )
            .await?;

        let mut data = Vec::new();

        for row in rows {
            let date = row.require_string("date")?;
            let count = row.require_u64("count")?;
            data.push((date, count));
        }

        Ok(Self::format_data(after, before, data))
    }

    /// Counts one journal entry per event by the given actor.
    pub async fn get_user(&self, user_id: u64) -> Result<Vec<HeatmapItem>> {
        let (after, before) = Self::get_dates();

        let rows = self
            .db
            .fetch_sql(
                "SELECT DATE(occurred_at, 'unixepoch') AS date, COUNT(1) AS count FROM journal_entries WHERE occurred_at >= ?1 AND occurred_at < ?2 AND actor_id = ?3 GROUP BY date ORDER BY date",
                &[
                    Value::from(after),
                    Value::from(before),
                    Value::from(user_id),
                ],
            )
            .await?;

        let mut data = Vec::new();

        for row in rows {
            let date = row.require_string("date")?;
            let count = row.require_u64("count")?;
            data.push((date, count));
        }

        Ok(Self::format_data(after, before, data))
    }

    fn format_data(after: u64, before: u64, data: Vec<(String, u64)>) -> Vec<HeatmapItem> {
        let items = data
            .into_iter()
            .map(|(date, value)| HeatmapItem { date, value })
            .collect();

        Self::normalize_heatmap(after, before, items)
    }

    fn get_dates() -> (u64, u64) {
        let today = Self::get_today();
        let after = today - 364 * 86400; // 364 days for full 52 weeks
        let before = today + 86400; // include data for today
        (after, before)
    }

    fn get_today() -> u64 {
        let now = get_timestamp();
        now - (now % 86400)
    }

    /// Make sure the heat map contains all dates, even when there's no activity.
    /// This makes sure that days after last activity are being displayed.
    fn normalize_heatmap(after: u64, before: u64, items: Vec<HeatmapItem>) -> Vec<HeatmapItem> {
        let mut map = Self::init_heatmap(after, before);

        for item in items {
            if map.contains_key(&item.date) {
                map.insert(item.date.clone(), item);
            }
        }

        map.into_values().collect()
    }

    /// Initialize an empty heatmap with all possible dates from the specified time range.
    fn init_heatmap(after: u64, before: u64) -> HashMap<String, HeatmapItem> {
        let mut map: HashMap<String, HeatmapItem> = HashMap::new();

        let mut timestamp = after;

        while timestamp <= before {
            if let Some(dt) = DateTime::from_timestamp(timestamp as i64, 0) {
                let date_str = dt.format("%Y-%m-%d").to_string();

                map.insert(
                    date_str.clone(),
                    HeatmapItem {
                        date: date_str,
                        value: 0,
                    },
                );
            }

            timestamp += 86400; // increment by one day
        }

        map
    }
}

impl Injectable for HeatmapService {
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

    async fn setup() -> HeatmapService {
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
            .build::<HeatmapService>()
            .expect("Error creating HeatmapService")
    }

    async fn insert_entry(
        db: &Database,
        id: u64,
        entity_kind: &str,
        entity_id: u64,
        occurred_at: u64,
        actor_id: u64,
    ) {
        db.execute_sql(
            "INSERT INTO journal_entries (id, entity_kind, entity_id, action, occurred_at, actor_id, source, correlation_id, changes) VALUES (?1, ?2, ?3, 'updated', ?4, ?5, 'web', NULL, ?6)",
            &[
                Value::from(id as i64),
                Value::from(entity_kind),
                Value::from(entity_id.to_string()),
                Value::from(occurred_at as i64),
                Value::from(actor_id as i64),
                Value::from(r#"[{"field":"state","old":null,"new":"alive"}]"#),
            ],
        )
        .await
        .expect("Error adding heatmap input.");
    }

    #[tokio::test]
    async fn test_get_total() {
        let service = setup().await;

        let today_ts = HeatmapService::get_today();
        let yesterday_ts = today_ts - 86400;

        insert_entry(&service.db, 1, "tree", 1, yesterday_ts + 3600, 1).await;
        insert_entry(&service.db, 2, "tree", 2, today_ts + 3600, 2).await;
        insert_entry(&service.db, 3, "tree", 2, today_ts + 7200, 1).await;
        insert_entry(&service.db, 4, "water_source", 2, today_ts + 7200, 1).await;

        let res = service.get_total(1).await.expect("Error getting heatmap.");

        let yesterday_str = DateTime::from_timestamp(yesterday_ts as i64, 0)
            .unwrap()
            .format("%Y-%m-%d")
            .to_string();
        let today_str = DateTime::from_timestamp(today_ts as i64, 0)
            .unwrap()
            .format("%Y-%m-%d")
            .to_string();

        let day1 = res.iter().find(|i| i.date == yesterday_str).unwrap();
        assert_eq!(day1.value, 1);

        let day2 = res.iter().find(|i| i.date == today_str).unwrap();
        assert_eq!(day2.value, 3);
    }

    #[tokio::test]
    async fn test_get_user() {
        let service = setup().await;

        let today_ts = HeatmapService::get_today();
        let yesterday_ts = today_ts - 86400;

        insert_entry(&service.db, 1, "tree", 1, yesterday_ts + 3600, 1).await;
        insert_entry(&service.db, 2, "tree", 2, today_ts + 3600, 2).await;
        insert_entry(&service.db, 3, "tree", 2, today_ts + 7200, 1).await;
        insert_entry(&service.db, 4, "water_source", 2, today_ts + 7200, 1).await;

        let res = service.get_user(1).await.expect("Error getting heatmap.");

        let yesterday_str = DateTime::from_timestamp(yesterday_ts as i64, 0)
            .unwrap()
            .format("%Y-%m-%d")
            .to_string();
        let today_str = DateTime::from_timestamp(today_ts as i64, 0)
            .unwrap()
            .format("%Y-%m-%d")
            .to_string();

        let day1 = res.iter().find(|i| i.date == yesterday_str).unwrap();
        assert_eq!(day1.value, 1);

        let day2 = res.iter().find(|i| i.date == today_str).unwrap();
        assert_eq!(day2.value, 2);
    }
}
