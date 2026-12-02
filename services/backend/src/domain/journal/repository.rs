use super::models::{EntityKind, JournalChange, JournalEntry};
use crate::infra::database::{Attributes, Database, InsertQuery, Value};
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
        let mut sql = "SELECT entry_id, occurred_at, actor_id, action, change_index, field, old_value, new_value FROM journal_changes WHERE entity_kind = ? AND entity_id = ? ORDER BY occurred_at DESC, entry_id DESC, change_index ASC".to_string();

        let mut params = vec![
            Value::from(kind.as_str()),
            Value::from(entity_id.to_string()),
        ];

        if let Some(value) = limit {
            sql.push_str(" LIMIT ?");
            params.push(Value::from(i64::try_from(value).unwrap_or(i64::MAX)));
        }

        if let Some(value) = offset {
            if limit.is_none() {
                sql.push_str(" LIMIT -1");
            }

            sql.push_str(" OFFSET ?");
            params.push(Value::from(i64::try_from(value).unwrap_or(i64::MAX)));
        }

        let rows = self.db.fetch_sql(&sql, &params).await?;

        rows.iter().map(Self::change_from_attributes).collect()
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

    fn change_from_attributes(row: &Attributes) -> Result<JournalChange> {
        Ok(JournalChange {
            entry_id: row.require_u64("entry_id")?,
            occurred_at: row.require_u64("occurred_at")?,
            actor_id: row.require_u64("actor_id")?,
            action: row.require_string("action")?,
            change_index: row.require_i64("change_index")?,
            field: row.require_string("field")?,
            old_value: row.get_string("old_value")?,
            new_value: row.get_string("new_value")?,
        })
    }
}

impl Injectable for JournalRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self::new(ctx.database()))
    }
}
