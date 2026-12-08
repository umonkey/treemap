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
            .with_value("instance_id", Value::from(entry.instance_id))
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

    pub async fn resolve_instance_id(
        &self,
        kind: EntityKind,
        entity_id: u64,
    ) -> Result<Option<u64>> {
        let table = match kind {
            EntityKind::Tree => "trees",
            EntityKind::WaterSource => "water_source",
            EntityKind::Panorama => "panoramas",
            EntityKind::User => "users",
            EntityKind::Alert => "chatbot_alerts",
        };

        let sql = format!("SELECT instance_id FROM `{table}` WHERE id = ?");
        let rows = self
            .db
            .fetch_sql(&sql, &[Value::from(entity_id as i64)])
            .await?;

        match rows.first() {
            Some(row) => Ok(Some(row.require_u64("instance_id")?)),
            None => Ok(None),
        }
    }

    pub async fn list_since(
        &self,
        instance_id: u64,
        kind: Option<EntityKind>,
        occurred_at: u64,
        id: u64,
        limit: u64,
    ) -> Result<Vec<JournalEntry>> {
        let sql = "SELECT * FROM journal_entries WHERE instance_id = ?1 AND (occurred_at > ?2 OR (occurred_at = ?2 AND id > ?3)) AND (?4 IS NULL OR entity_kind = ?4) ORDER BY occurred_at, id LIMIT ?5";

        let kind = kind
            .map(|kind| Value::from(kind.as_str()))
            .unwrap_or(Value::Null);

        let params = [
            Value::from(instance_id),
            Value::from(occurred_at),
            Value::from(id),
            kind,
            Value::from(limit),
        ];

        let rows = self.db.fetch_sql(sql, &params).await?;

        rows.iter().map(JournalEntry::from_attributes).collect()
    }

    #[cfg(test)]
    pub async fn find_changes(
        &self,
        kind: EntityKind,
        entity_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        let sql = "SELECT id, entity_kind, entity_id, occurred_at, actor_id, changes FROM journal_entries WHERE entity_kind = ? AND entity_id = ? ORDER BY occurred_at DESC, id DESC";

        let params = [
            Value::from(kind.as_str()),
            Value::from(entity_id.to_string()),
        ];

        self.collect_changes(sql, &params, None, limit, offset)
            .await
    }

    pub async fn find_entity_changes(
        &self,
        instance_id: u64,
        kind: EntityKind,
        entity_id: u64,
        field: Option<&str>,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        let sql = "SELECT id, entity_kind, entity_id, occurred_at, actor_id, changes FROM journal_entries WHERE instance_id = ?1 AND entity_kind = ?2 AND entity_id = ?3 ORDER BY occurred_at DESC, id DESC";

        let params = [
            Value::from(instance_id),
            Value::from(kind.as_str()),
            Value::from(entity_id.to_string()),
        ];

        self.collect_changes(sql, &params, field, limit, offset)
            .await
    }

    pub async fn find_changes_by_actor(
        &self,
        actor_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        let sql = "SELECT id, entity_kind, entity_id, occurred_at, actor_id, changes FROM journal_entries WHERE actor_id = ? ORDER BY occurred_at DESC, id DESC";

        let params = [Value::from(actor_id)];

        self.collect_changes(sql, &params, None, limit, offset)
            .await
    }

    async fn collect_changes(
        &self,
        sql: &str,
        params: &[Value],
        field: Option<&str>,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        let rows = self.db.fetch_sql(sql, params).await?;
        let mut changes = Vec::new();

        for row in rows.iter() {
            let entry_id = row.require_u64("id")?;
            let entity_kind_name = row.require_string("entity_kind")?;

            let entity_kind = EntityKind::from_name(&entity_kind_name).ok_or_else(|| {
                Error::DatabaseStructure(format!("Unknown journal entity kind: {entity_kind_name}"))
            })?;

            let entity_id_text = row.require_string("entity_id")?;

            let entity_id = entity_id_text.parse::<u64>().map_err(|_| {
                Error::DatabaseStructure(format!(
                    "Journal entity_id is not a number: {entity_id_text}"
                ))
            })?;

            let occurred_at = row.require_u64("occurred_at")?;
            let actor_id = row.require_u64("actor_id")?;
            let encoded = row.require_string("changes")?;
            let entry_changes: Vec<Change> = serde_json::from_str(&encoded)?;

            for change in entry_changes.iter() {
                if let Some(expected_field) = field {
                    if change.field != expected_field {
                        continue;
                    }
                }

                changes.push(JournalChange {
                    entry_id,
                    entity_kind,
                    entity_id,
                    occurred_at,
                    actor_id,
                    field: change.field.clone(),
                    new_value: render_value(&change.field, change.new.as_ref()),
                });
            }
        }

        let start = usize::try_from(offset.unwrap_or(0)).unwrap_or(usize::MAX);
        let take = usize::try_from(limit.unwrap_or(u64::MAX)).unwrap_or(usize::MAX);

        Ok(changes.into_iter().skip(start).take(take).collect())
    }
}

/// Renders a stored value the way the history endpoint returns it: as text,
/// with null rendered as absent, booleans as 1 or 0, and numeric `osm_id` /
/// `replaced_by` values formatted as unsigned integers.
fn render_value(field: &str, value: Option<&serde_json::Value>) -> Option<String> {
    match value? {
        serde_json::Value::Null => None,
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Bool(flag) => Some(if *flag { "1" } else { "0" }.to_string()),
        serde_json::Value::Number(num) if matches!(field, "osm_id" | "replaced_by") => {
            if let Some(id) = num.as_u64() {
                Some(id.to_string())
            } else if let Some(float) = num.as_f64() {
                if float.is_finite() && float >= 0.0 {
                    Some((float as u64).to_string())
                } else {
                    Some(num.to_string())
                }
            } else {
                Some(num.to_string())
            }
        }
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
            instance_id: 1,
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
        repo.list_since(1, kind, 0, 0, limit)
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
            .list_since(1, None, 0, 0, 2)
            .await
            .expect("Error reading journal.");

        let last = first.last().expect("Expected a first page.");
        let second = repo
            .list_since(1, None, last.occurred_at, last.id, 2)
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
            instance_id: 1,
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
            .list_since(1, Some(EntityKind::Tree), 0, 0, 10)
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

    #[test]
    fn test_render_value_formats_id_fields_as_u64_strings() {
        assert_eq!(
            render_value("osm_id", Some(&serde_json::json!(13893913103.0))),
            Some("13893913103".to_string())
        );
        assert_eq!(
            render_value(
                "replaced_by",
                Some(&serde_json::json!(3.0094813930363706e+17))
            ),
            Some("300948139303637056".to_string())
        );
        assert_eq!(
            render_value("osm_id", Some(&serde_json::json!(13893913103_u64))),
            Some("13893913103".to_string())
        );
        assert_eq!(
            render_value(
                "replaced_by",
                Some(&serde_json::json!(300948139303637056_u64))
            ),
            Some("300948139303637056".to_string())
        );
        assert_eq!(render_value("osm_id", Some(&serde_json::Value::Null)), None);
        assert_eq!(render_value("replaced_by", None), None);
        assert_eq!(
            render_value("height", Some(&serde_json::json!(5.5))),
            Some("5.5".to_string())
        );
    }

    #[tokio::test]
    async fn test_find_changes_formats_id_floats() {
        let repo = setup().await;

        repo.append(&JournalEntry {
            id: 60,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 99,
            action: Action::Updated,
            occurred_at: 5000,
            actor_id: 3,
            source: Source::Web,
            correlation_id: None,
            changes: vec![
                Change::number("osm_id", None, 13893913103.0),
                Change::number("replaced_by", None, 3.0094813930363706e+17),
                Change::number("height", None, 5.5),
            ],
        })
        .await
        .expect("Error appending entry.");

        let changes = repo
            .find_changes(EntityKind::Tree, 99, None, None)
            .await
            .expect("Error finding changes.");

        assert_eq!(changes.len(), 3);
        assert_eq!(changes[0].field, "osm_id");
        assert_eq!(changes[0].new_value.as_deref(), Some("13893913103"));
        assert_eq!(changes[1].field, "replaced_by");
        assert_eq!(changes[1].new_value.as_deref(), Some("300948139303637056"));
        assert_eq!(changes[2].field, "height");
        assert_eq!(changes[2].new_value.as_deref(), Some("5.5"));
    }

    #[tokio::test]
    async fn test_find_changes_by_actor_paginates_newest_first() {
        let repo = setup().await;

        repo.append(&JournalEntry {
            id: 70,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 1,
            action: Action::Created,
            occurred_at: 100,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![Change::number("height", None, 4.0)],
        })
        .await
        .unwrap();

        repo.append(&JournalEntry {
            id: 71,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 2,
            action: Action::Updated,
            occurred_at: 200,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![
                Change::number("height", Some(4.0), 5.0),
                Change::text("notes", None, "healthy"),
            ],
        })
        .await
        .unwrap();

        repo.append(&JournalEntry {
            id: 72,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 3,
            action: Action::Created,
            occurred_at: 300,
            actor_id: 8,
            source: Source::Web,
            correlation_id: None,
            changes: vec![Change::number("height", None, 6.0)],
        })
        .await
        .unwrap();

        let first = repo
            .find_changes_by_actor(7, Some(2), Some(0))
            .await
            .unwrap();
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].entry_id, 71);
        assert_eq!(first[0].entity_kind, EntityKind::Tree);
        assert_eq!(first[0].entity_id, 2);
        assert_eq!(first[1].entry_id, 71);

        let second = repo
            .find_changes_by_actor(7, Some(2), Some(2))
            .await
            .unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].entry_id, 70);
        assert_eq!(second[0].entity_kind, EntityKind::Tree);
        assert_eq!(second[0].entity_id, 1);
    }

    #[tokio::test]
    async fn test_list_since_filters_by_instance_id() {
        let repo = setup().await;

        let mut e1 = entry(80, 1000, EntityKind::Tree, Action::Created);
        e1.instance_id = 1;

        let mut e2 = entry(81, 2000, EntityKind::Tree, Action::Created);
        e2.instance_id = 2;

        repo.append(&e1).await.expect("Error appending entry 1.");
        repo.append(&e2).await.expect("Error appending entry 2.");

        let inst1 = repo
            .list_since(1, Some(EntityKind::Tree), 0, 0, 10)
            .await
            .expect("Error listing instance 1.");
        assert_eq!(inst1.iter().map(|e| e.id).collect::<Vec<_>>(), vec![80]);

        let inst2 = repo
            .list_since(2, Some(EntityKind::Tree), 0, 0, 10)
            .await
            .expect("Error listing instance 2.");
        assert_eq!(inst2.iter().map(|e| e.id).collect::<Vec<_>>(), vec![81]);
    }

    #[tokio::test]
    async fn test_find_entity_changes_filters_by_instance_field_and_paginates() {
        let repo = setup().await;

        repo.append(&JournalEntry {
            id: 90,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 55,
            action: Action::Created,
            occurred_at: 100,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![
                Change::number("height", None, 4.0),
                Change::text("notes", None, "first"),
            ],
        })
        .await
        .unwrap();

        repo.append(&JournalEntry {
            id: 91,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 55,
            action: Action::Updated,
            occurred_at: 200,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![
                Change::number("height", Some(4.0), 5.0),
                Change::text("notes", Some("first"), "second"),
            ],
        })
        .await
        .unwrap();

        repo.append(&JournalEntry {
            id: 92,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 55,
            action: Action::Updated,
            occurred_at: 300,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![Change::number("height", Some(5.0), 6.0)],
        })
        .await
        .unwrap();

        repo.append(&JournalEntry {
            id: 93,
            instance_id: 2,
            entity_kind: EntityKind::Tree,
            entity_id: 55,
            action: Action::Updated,
            occurred_at: 400,
            actor_id: 7,
            source: Source::Web,
            correlation_id: None,
            changes: vec![Change::number("height", None, 9.0)],
        })
        .await
        .unwrap();

        let all = repo
            .find_entity_changes(1, EntityKind::Tree, 55, None, None, None)
            .await
            .unwrap();
        assert_eq!(all.len(), 5);
        assert_eq!(all[0].entry_id, 92);

        let height_page_1 = repo
            .find_entity_changes(1, EntityKind::Tree, 55, Some("height"), Some(2), Some(0))
            .await
            .unwrap();
        assert_eq!(height_page_1.len(), 2);
        assert_eq!(height_page_1[0].entry_id, 92);
        assert_eq!(height_page_1[0].new_value.as_deref(), Some("6.0"));
        assert_eq!(height_page_1[1].entry_id, 91);
        assert_eq!(height_page_1[1].new_value.as_deref(), Some("5.0"));

        let height_page_2 = repo
            .find_entity_changes(1, EntityKind::Tree, 55, Some("height"), Some(2), Some(2))
            .await
            .unwrap();
        assert_eq!(height_page_2.len(), 1);
        assert_eq!(height_page_2[0].entry_id, 90);
        assert_eq!(height_page_2[0].new_value.as_deref(), Some("4.0"));

        let inst2 = repo
            .find_entity_changes(2, EntityKind::Tree, 55, None, None, None)
            .await
            .unwrap();
        assert_eq!(inst2.len(), 1);
        assert_eq!(inst2[0].entry_id, 93);
    }
}
