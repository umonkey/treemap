use crate::domain::journal::{Change, Cursor, JournalEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct EntityHistoryPath {
    pub entity_type: String,
    pub entity_id: u64,
}

#[derive(Debug, Deserialize)]
pub struct FieldHistoryPath {
    pub entity_type: String,
    pub entity_id: u64,
    pub field_name: String,
}

#[derive(Debug, Deserialize)]
pub struct JournalQuery {
    pub cursor: Option<String>,
    pub limit: Option<u64>,
    pub kind: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct JournalEntryRead {
    pub cursor: String,
    pub id: String,
    pub entity_kind: String,
    pub entity_id: String,
    pub action: String,
    pub occurred_at: u64,
    pub actor_id: String,
    pub correlation_id: Option<String>,
    pub source: String,
    pub changes: Vec<Change>,
}

impl JournalEntryRead {
    pub fn from_entry(entry: &JournalEntry) -> Self {
        Self {
            cursor: Cursor::from_entry(entry).render(),
            id: entry.id.to_string(),
            entity_kind: entry.entity_kind.as_str().to_string(),
            entity_id: entry.entity_id.to_string(),
            action: entry.action.as_str().to_string(),
            occurred_at: entry.occurred_at,
            actor_id: entry.actor_id.to_string(),
            correlation_id: entry.correlation_id.clone(),
            source: entry.source.as_str().to_string(),
            changes: entry.changes.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct JournalList {
    pub entries: Vec<JournalEntryRead>,
    pub next_cursor: Option<String>,
}
