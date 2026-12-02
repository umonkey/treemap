use super::models::{Change, EntityKind, JournalChange, JournalEntry};
use crate::infra::database::{Database, InsertQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
use std::collections::HashSet;
use std::sync::Arc;

const TABLE: &str = "journal_entries";

pub struct JournalRepository {
    db: Arc<Database>,
}

impl JournalRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub async fn append(&self, entry: &JournalEntry) -> Result<()> {
        let id = if entry.id == 0 {
            get_unique_id()?
        } else {
            entry.id
        };

        let occurred_at = if entry.occurred_at == 0 {
            get_timestamp()
        } else {
            entry.occurred_at
        };

        let changes = serde_json::to_string(&entry.changes)?;

        let query = InsertQuery::new(TABLE)
            .with_value("id", Value::from(id))
            .with_value("entity_kind", Value::from(entry.entity_kind.as_str()))
            .with_value("entity_id", Value::from(entry.entity_id.to_string()))
            .with_value("action", Value::from(entry.action.as_str()))
            .with_value("occurred_at", Value::from(occurred_at))
            .with_value("actor_id", Value::from(entry.actor_id))
            .with_value("source", Value::from(entry.source.as_str()))
            .with_value("correlation_id", Value::from(entry.correlation_id.clone()))
            .with_value("changes", Value::from(changes));

        self.db.add_record(query).await?;

        Ok(())
    }

    pub async fn find_changes(
        &self,
        kind: EntityKind,
        entity_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        let sql = "SELECT id, occurred_at, actor_id, action, changes FROM journal_entries WHERE entity_kind = ? AND entity_id = ? ORDER BY occurred_at DESC, id DESC";

        let params = [
            Value::from(kind.as_str()),
            Value::from(entity_id.to_string()),
        ];

        let rows = self.db.fetch_sql(sql, &params).await?;
        let mut changes = Vec::new();

        for row in rows.iter() {
            let entry_id = row.require_u64("id")?;
            let occurred_at = row.require_u64("occurred_at")?;
            let actor_id = row.require_u64("actor_id")?;
            let action = row.require_string("action")?;
            let encoded = row.require_string("changes")?;
            let entry_changes: Vec<Change> = serde_json::from_str(&encoded)?;

            for (index, change) in entry_changes.iter().enumerate() {
                changes.push(JournalChange {
                    entry_id,
                    occurred_at,
                    actor_id,
                    action: action.clone(),
                    change_index: i64::try_from(index).unwrap_or(i64::MAX),
                    field: change.field.clone(),
                    old_value: render_value(change.old.as_ref()),
                    new_value: render_value(change.new.as_ref()),
                });
            }
        }

        let start = usize::try_from(offset.unwrap_or(0)).unwrap_or(usize::MAX);
        let take = usize::try_from(limit.unwrap_or(u64::MAX)).unwrap_or(usize::MAX);

        Ok(changes.into_iter().skip(start).take(take).collect())
    }

    pub async fn existing_correlation_ids(&self, ids: &[String]) -> Result<HashSet<String>> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }

        let placeholders = vec!["?"; ids.len()].join(", ");

        let sql = format!(
            "SELECT correlation_id FROM journal_entries WHERE correlation_id IN ({placeholders})"
        );

        let params = ids
            .iter()
            .map(|id| Value::from(id.as_str()))
            .collect::<Vec<_>>();

        let rows = self.db.fetch_sql(&sql, &params).await?;

        let mut ids = HashSet::new();

        for row in rows {
            if let Some(id) = row.get_string("correlation_id")? {
                ids.insert(id);
            }
        }

        Ok(ids)
    }
}

/// Renders a stored value the way the history endpoint returns it: as text,
/// with null rendered as absent and booleans as 1 or 0.
fn render_value(value: Option<&serde_json::Value>) -> Option<String> {
    match value? {
        serde_json::Value::Null => None,
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Bool(flag) => Some(if *flag { "1" } else { "0" }.to_string()),
        other => Some(other.to_string()),
    }
}

impl Injectable for JournalRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self::new(ctx.database()))
    }
}
