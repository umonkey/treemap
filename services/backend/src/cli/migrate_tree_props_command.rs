use crate::domain::journal::{
    field, validate, Action, Change, EntityKind, JournalEntry, JournalRepository, JournalService,
    Source,
};
use crate::domain::prop::PropRecord;
use crate::infra::database::{Attributes, Database, Value};
use crate::services::{AppState, Context, ContextExt};
use crate::types::Result;
use log::{info, warn};
use std::sync::Arc;

const PAGE_SIZE: i64 = 500;
const CORRELATION_PREFIX: &str = "trees_props:";

pub async fn migrate_tree_props_command() -> Result<()> {
    let state = AppState::new().await?.with_source(Source::Cli);
    let db = state.database();
    let repository = JournalRepository::new(db.clone());

    info!("Starting trees_props journal migration...");

    let mut cursor: Option<u64> = None;
    let mut found = 0;
    let mut imported = 0;
    let mut skipped = 0;
    let mut sample_tree = None;

    loop {
        let rows = fetch_page(&db, cursor).await?;

        if rows.is_empty() {
            break;
        }

        let is_last_page = (rows.len() as i64) < PAGE_SIZE;

        found += rows.len();

        let records = rows
            .iter()
            .map(PropRecord::from_attributes)
            .collect::<Result<Vec<_>>>()?;

        if let Some(last) = records.last() {
            cursor = Some(last.id);
        }

        let correlation_ids = records
            .iter()
            .map(|record| format!("{CORRELATION_PREFIX}{}", record.id))
            .collect::<Vec<_>>();

        let existing = repository
            .existing_correlation_ids(&correlation_ids)
            .await?;

        let mut batch = Vec::with_capacity(records.len());

        for (record, correlation_id) in records.into_iter().zip(correlation_ids) {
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
        }

        imported += flush(&db, batch).await?;

        if is_last_page {
            break;
        }
    }

    info!("Found {found} trees_props rows, imported {imported}, skipped {skipped}.");

    log_sample(&state, sample_tree).await?;

    Ok(())
}

// trees_props has no index on (added_at, id), so paging on that pair makes
// every page scan and sort the whole table. `id` is the primary key, so page
// on it instead; display chronology is unaffected because journal reads order
// by occurred_at first.
async fn fetch_page(db: &Arc<Database>, cursor: Option<u64>) -> Result<Vec<Attributes>> {
    let Some(id) = cursor else {
        return db
            .fetch_sql(
                "SELECT id, tree_id, added_at, added_by, name, value FROM trees_props ORDER BY id ASC LIMIT ?1",
                &[Value::from(PAGE_SIZE)],
            )
            .await;
    };

    db.fetch_sql(
        "SELECT id, tree_id, added_at, added_by, name, value FROM trees_props WHERE id > ?1 ORDER BY id ASC LIMIT ?2",
        &[Value::from(id), Value::from(PAGE_SIZE)],
    )
    .await
}

async fn flush(db: &Arc<Database>, batch: Vec<JournalEntry>) -> Result<usize> {
    if batch.is_empty() {
        return Ok(0);
    }

    let tx = db.transact().await?;
    let repository = JournalRepository::new(Arc::new(tx.clone()));

    for entry in &batch {
        repository.append(entry).await?;
    }

    tx.commit().await?;

    Ok(batch.len())
}

// A diagnostic, not a verifier: it only shows that the imported rows are
// readable through the journal service.
async fn log_sample(state: &AppState, tree_id: Option<u64>) -> Result<()> {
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
        // Legacy import exception documented in ADR 0032: a field name the
        // registry does not know is imported as display-only text so the old
        // history stays visible instead of being rejected.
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
