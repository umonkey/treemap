use crate::domain::tree::TreeRepository;
use crate::infra::database::Value;
use crate::services::{AppState, Context, ContextExt};
use crate::types::Result;
use log::info;

pub async fn migrate_timestamps_command() -> Result<()> {
    let state = AppState::new().await?;

    let db = state.database();
    let trees_repo = state.build::<TreeRepository>()?;

    info!("Starting timestamp migration...");

    let trees = trees_repo.all().await?;
    info!("Found {} trees to process.", trees.len());

    for tree in trees {
        let mut updates: Vec<(&str, u64)> = Vec::new();

        // 1. Images from trees_files
        let sql = "SELECT MAX(added_at) as last_update FROM trees_files WHERE tree_id = ?";
        let params = &[Value::from(tree.id as i64)];
        let rows = db.fetch_sql(sql, params).await?;
        if let Some(row) = rows.first() {
            if let Ok(Some(ts)) = row.get_u64("last_update") {
                updates.push(("images_updated_at", ts));
            }
        }

        // 2. Observations from observations
        let sql = "SELECT MAX(created_at) as last_update FROM observations WHERE tree_id = ?";
        let params = &[Value::from(tree.id as i64)];
        let rows = db.fetch_sql(sql, params).await?;
        if let Some(row) = rows.first() {
            if let Ok(Some(ts)) = row.get_u64("last_update") {
                updates.push(("observations_updated_at", ts));
            }
        }

        if !updates.is_empty() {
            let mut sql = "UPDATE trees SET ".to_string();
            let mut sets = Vec::new();
            let mut params = Vec::new();

            for (field, ts) in updates {
                sets.push(format!("{} = ?", field));
                params.push(Value::from(ts as i64));
            }

            sql.push_str(&sets.join(", "));
            sql.push_str(" WHERE id = ?");
            params.push(Value::from(tree.id as i64));

            db.execute_sql(&sql, &params).await?;
        }
    }

    info!("Timestamp migration completed.");

    Ok(())
}
