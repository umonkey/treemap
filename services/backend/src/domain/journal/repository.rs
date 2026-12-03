use super::models::{Change, EntityKind, JournalChange, JournalEntry};
use crate::infra::database::{Database, InsertQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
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

    pub async fn list_since(
        &self,
        kind: Option<EntityKind>,
        occurred_at: u64,
        id: u64,
        limit: u64,
    ) -> Result<Vec<JournalEntry>> {
        let sql = "SELECT * FROM journal_entries WHERE (occurred_at > ?1 OR (occurred_at = ?1 AND id > ?2)) AND (?3 IS NULL OR entity_kind = ?3) ORDER BY occurred_at, id LIMIT ?4";

        let kind = kind
            .map(|kind| Value::from(kind.as_str()))
            .unwrap_or(Value::Null);

        let params = [
            Value::from(occurred_at),
            Value::from(id),
            kind,
            Value::from(limit),
        ];

        let rows = self.db.fetch_sql(sql, &params).await?;

        rows.iter().map(JournalEntry::from_attributes).collect()
    }

    pub async fn find_changes(
        &self,
        kind: EntityKind,
        entity_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        let sql = "SELECT id, occurred_at, actor_id, changes FROM journal_entries WHERE entity_kind = ? AND entity_id = ? ORDER BY occurred_at DESC, id DESC";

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
            let encoded = row.require_string("changes")?;
            let entry_changes: Vec<Change> = serde_json::from_str(&encoded)?;

            for change in entry_changes.iter() {
                changes.push(JournalChange {
                    entry_id,
                    occurred_at,
                    actor_id,
                    field: change.field.clone(),
                    new_value: render_value(change.new.as_ref()),
                });
            }
        }

        let start = usize::try_from(offset.unwrap_or(0)).unwrap_or(usize::MAX);
        let take = usize::try_from(limit.unwrap_or(u64::MAX)).unwrap_or(usize::MAX);

        Ok(changes.into_iter().skip(start).take(take).collect())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::journal::models::{Action, Source};
    use crate::services::AppState;

    async fn setup() -> JournalRepository {
        let state = AppState::new().await.expect("Error creating app state.");

        JournalRepository::new(state.database())
    }

    fn entry(id: u64, occurred_at: u64, kind: EntityKind, action: Action) -> JournalEntry {
        JournalEntry {
            id,
            entity_kind: kind,
            entity_id: 42,
            action,
            occurred_at,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![Change::number("height", None, 5.0)],
        }
    }

    async fn entry_ids(repo: &JournalRepository, kind: Option<EntityKind>, limit: u64) -> Vec<u64> {
        repo.list_since(kind, 0, 0, limit)
            .await
            .expect("Error reading journal.")
            .iter()
            .map(|entry| entry.id)
            .collect()
    }

    #[tokio::test]
    async fn test_list_since_pages_by_occurred_at_and_id() {
        let repo = setup().await;

        let entries = [
            entry(10, 1000, EntityKind::Tree, Action::Created),
            entry(12, 2000, EntityKind::Tree, Action::Confirmed),
            entry(11, 2000, EntityKind::Tree, Action::Updated),
            entry(13, 3000, EntityKind::WaterSource, Action::Created),
        ];

        for entry in &entries {
            repo.append(entry).await.expect("Error appending entry.");
        }

        let all = entry_ids(&repo, None, 10).await;

        assert_eq!(all, vec![10, 11, 12, 13]);

        let first = repo
            .list_since(None, 0, 0, 2)
            .await
            .expect("Error reading journal.");

        let last = first.last().expect("Expected a first page.");
        let second = repo
            .list_since(None, last.occurred_at, last.id, 2)
            .await
            .expect("Error reading journal.");
        let ids: Vec<u64> = second.iter().map(|entry| entry.id).collect();

        assert_eq!(ids, vec![12, 13]);
        assert_eq!(
            entry_ids(&repo, Some(EntityKind::Tree), 10).await,
            vec![10, 11, 12]
        );
    }

    #[tokio::test]
    async fn test_list_since_parses_merged_row() {
        let repo = setup().await;

        repo.append(&JournalEntry {
            id: 50,
            entity_kind: EntityKind::Tree,
            entity_id: 10,
            action: Action::Merged,
            occurred_at: 4000,
            actor_id: 3,
            source: Source::Web,
            correlation_id: Some("corr-1".to_string()),
            changes: vec![
                Change::text("state", Some("alive"), "replaced"),
                Change::id("merged_from", None, 31),
            ],
        })
        .await
        .expect("Error appending entry.");

        let entries = repo
            .list_since(Some(EntityKind::Tree), 0, 0, 10)
            .await
            .expect("Error reading journal.");
        let entry = entries.first().expect("Expected an entry.");

        assert_eq!(entry.id, 50);
        assert_eq!(entry.entity_kind, EntityKind::Tree);
        assert_eq!(entry.entity_id, 10);
        assert_eq!(entry.action, Action::Merged);
        assert_eq!(entry.source, Source::Web);
        assert_eq!(entry.correlation_id.as_deref(), Some("corr-1"));
        assert_eq!(entry.changes.len(), 2);

        let merged_from = entry
            .changes
            .iter()
            .find(|change| change.field == "merged_from")
            .expect("Missing merged_from change.");

        assert_eq!(merged_from.new, Some(serde_json::json!(31)));
    }
}
