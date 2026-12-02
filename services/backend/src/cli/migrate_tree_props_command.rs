use crate::domain::journal::{
    field, validate, Action, Change, EntityKind, JournalEntry, JournalRepository, JournalService,
    Source,
};
use crate::domain::prop::PropRecord;
use crate::infra::database::Database;
use crate::services::{AppState, Context, ContextExt};
use crate::types::Result;
use log::{info, warn};
use std::sync::Arc;

const BATCH_SIZE: usize = 500;
const CORRELATION_PREFIX: &str = "trees_props:";

pub async fn migrate_tree_props_command() -> Result<()> {
    let state = AppState::new().await?.with_source(Source::Cli);
    let db = state.database();

    info!("Starting trees_props journal migration...");

    let rows = db
        .fetch_sql(
            "SELECT id, tree_id, added_at, added_by, name, value FROM trees_props ORDER BY added_at ASC, id ASC",
            &[],
        )
        .await?;

    let found = rows.len();

    let records = rows
        .iter()
        .map(PropRecord::from_attributes)
        .collect::<Result<Vec<_>>>()?;

    let repository = JournalRepository::new(db.clone());
    let existing = repository
        .existing_correlation_ids(&format!("{CORRELATION_PREFIX}%"))
        .await?;

    let mut imported = 0;
    let mut skipped = 0;
    let mut sample_tree = None;
    let mut batch: Vec<JournalEntry> = Vec::with_capacity(BATCH_SIZE);

    for record in records {
        let correlation_id = format!("{CORRELATION_PREFIX}{}", record.id);

        if existing.contains(&correlation_id) {
            skipped += 1;
            continue;
        }

        let Some(changes) = changes_for(&record) else {
            skipped += 1;
            continue;
        };

        if sample_tree.is_none() {
            sample_tree = Some(record.tree_id);
        }

        batch.push(JournalEntry {
            id: 0,
            entity_kind: EntityKind::Tree,
            entity_id: record.tree_id,
            action: Action::Imported,
            occurred_at: record.added_at,
            actor_id: record.added_by,
            source: Source::Cli,
            correlation_id: Some(correlation_id),
            changes,
        });

        if batch.len() >= BATCH_SIZE {
            imported += flush(&db, std::mem::take(&mut batch)).await?;
        }
    }

    if !batch.is_empty() {
        imported += flush(&db, batch).await?;
    }

    info!("Found {found} trees_props rows, imported {imported}, skipped {skipped}.");

    verify_sample(&state, sample_tree).await?;

    Ok(())
}

async fn flush(db: &Arc<Database>, batch: Vec<JournalEntry>) -> Result<usize> {
    let tx = db.transact().await?;
    let repository = Arc::new(JournalRepository::new(Arc::new(tx.clone())));
    let journal = JournalService::new(repository.clone(), Source::Cli);

    for entry in &batch {
        if entry.occurred_at == 0 {
            // No original timestamp to preserve; let the service stamp it.
            journal
                .record(
                    entry.entity_kind,
                    entry.entity_id,
                    entry.action,
                    entry.actor_id,
                    entry.correlation_id.as_deref(),
                    entry.changes.clone(),
                )
                .await?;
        } else {
            repository.append(entry).await?;
        }
    }

    tx.commit().await?;

    Ok(batch.len())
}

async fn verify_sample(state: &AppState, tree_id: Option<u64>) -> Result<()> {
    let Some(tree_id) = tree_id else {
        return Ok(());
    };

    let journal = state.build::<JournalService>()?;
    let changes = journal.tree_history(tree_id, Some(5), None).await?;

    for change in changes {
        info!(
            "Journal sample: entry {} at {} by {} action {} index {} field {} old {:?} new {:?}.",
            change.entry_id,
            change.occurred_at,
            change.actor_id,
            change.action,
            change.change_index,
            change.field,
            change.old_value,
            change.new_value,
        );
    }

    Ok(())
}

fn changes_for(record: &PropRecord) -> Option<Vec<Change>> {
    if record.name == "location" {
        let Some((lat, lon)) = record.value.split_once(',') else {
            warn!(
                "Skipping trees_props row {}: cannot parse location {:?}.",
                record.id, record.value
            );
            return None;
        };

        let Ok(lat) = lat.trim().parse::<f64>() else {
            warn!(
                "Skipping trees_props row {}: cannot parse latitude {:?}.",
                record.id, lat
            );
            return None;
        };

        let Ok(lon) = lon.trim().parse::<f64>() else {
            warn!(
                "Skipping trees_props row {}: cannot parse longitude {:?}.",
                record.id, lon
            );
            return None;
        };

        return Some(vec![
            Change::number("lat", None, lat),
            Change::number("lon", None, lon),
        ]);
    }

    let registered = field(EntityKind::Tree, &record.name);
    let value = record.value.as_str();

    let change = if value.is_empty() && registered.is_some_and(|field| field.default.is_null()) {
        Change::new(record.name.clone(), None, Some(serde_json::Value::Null))
    } else if registered.is_some_and(|field| field.column.is_none()) {
        match value.parse::<u64>() {
            Ok(id) => Change::id(record.name.clone(), None, id),

            Err(_) => {
                warn!(
                    "trees_props row {}: {:?} is not an id, keeping it as text.",
                    record.id, record.value
                );

                Change::text(record.name.clone(), None, value)
            }
        }
    } else if is_numeric(&record.name) {
        match value.parse::<f64>() {
            Ok(number) => Change::number(record.name.clone(), None, number),

            Err(_) => {
                warn!(
                    "trees_props row {}: {:?} is not a number, keeping it as text.",
                    record.id, record.value
                );

                Change::text(record.name.clone(), None, value)
            }
        }
    } else {
        if let Err(error) = validate(EntityKind::Tree, &record.name) {
            warn!(
                "trees_props row {}: {error}, keeping it as text.",
                record.id
            );
        }

        Change::text(record.name.clone(), None, value)
    };

    Some(vec![change])
}

fn is_numeric(name: &str) -> bool {
    matches!(
        name,
        "height"
            | "circumference"
            | "diameter"
            | "year"
            | "replaces"
            | "replaced_by"
            | "osm_id"
            | "thumbnail_file_id"
            | "lat"
            | "lon"
            | "merged_from"
    )
}
