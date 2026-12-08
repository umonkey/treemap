use super::models::{Action, Change, EntityKind, JournalChange, JournalEntry, Source};
use super::registry;
use super::repository::JournalRepository;
use crate::services::{Context, Injectable};
use crate::types::*;
use std::sync::Arc;

/// A position in the journal feed, rendered as `occurred_at:id`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    pub occurred_at: u64,
    pub id: u64,
}

impl Cursor {
    pub fn from_entry(entry: &JournalEntry) -> Self {
        Self {
            occurred_at: entry.occurred_at,
            id: entry.id,
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        let (occurred_at, id) = value
            .split_once(':')
            .ok_or_else(|| Self::malformed_cursor(value))?;

        let occurred_at = occurred_at
            .parse::<u64>()
            .map_err(|_| Self::malformed_cursor(value))?;
        let id = id
            .parse::<u64>()
            .map_err(|_| Self::malformed_cursor(value))?;

        Ok(Self { occurred_at, id })
    }

    pub fn render(&self) -> String {
        format!("{}:{}", self.occurred_at, self.id)
    }

    fn malformed_cursor(value: &str) -> Error {
        Error::BadRequestMessage(format!("Malformed journal cursor: {value}"))
    }
}

pub struct JournalService {
    entries: Arc<JournalRepository>,
    source: Source,
}

impl JournalService {
    pub async fn record(
        &self,
        kind: EntityKind,
        entity_id: u64,
        action: Action,
        actor_id: u64,
        correlation_id: Option<&str>,
        changes: Vec<Change>,
    ) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }

        for change in &changes {
            registry::validate(kind, &change.field)?;
        }

        let instance_id = self
            .entries
            .resolve_instance_id(kind, entity_id)
            .await?
            .unwrap_or(1);

        let entry = JournalEntry {
            id: 0,
            instance_id,
            entity_kind: kind,
            entity_id,
            action,
            occurred_at: 0,
            actor_id,
            source: self.source,
            correlation_id: correlation_id.map(str::to_string),
            changes,
        };

        self.entries.append(&entry).await
    }

    pub async fn feed(
        &self,
        instance_id: u64,
        cursor: Option<&str>,
        kind: EntityKind,
        limit: u64,
    ) -> Result<Vec<JournalEntry>> {
        let cursor = match cursor {
            Some(value) => Cursor::parse(value)?,
            None => Cursor::default(),
        };

        self.entries
            .list_since(
                instance_id,
                Some(kind),
                cursor.occurred_at,
                cursor.id,
                limit,
            )
            .await
    }

    pub async fn entity_history(
        &self,
        instance_id: u64,
        kind: EntityKind,
        entity_id: u64,
        field: Option<&str>,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        self.entries
            .find_entity_changes(instance_id, kind, entity_id, field, limit, offset)
            .await
    }

    #[cfg(test)]
    pub async fn water_history(
        &self,
        water_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        self.entries
            .find_changes(EntityKind::WaterSource, water_id, limit, offset)
            .await
    }

    pub async fn alert_history(
        &self,
        alert_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        self.entries
            .find_changes(EntityKind::Alert, alert_id, limit, offset)
            .await
    }

    pub async fn user_history(
        &self,
        actor_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        self.entries
            .find_changes_by_actor(actor_id, limit, offset)
            .await
    }
}

impl Injectable for JournalService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            entries: Arc::new(JournalRepository::new(ctx.database())),
            source: ctx.source(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_round_trip() {
        let cursor = Cursor::parse("1700000000:42").expect("Error parsing cursor.");

        assert_eq!(cursor.occurred_at, 1700000000);
        assert_eq!(cursor.id, 42);
        assert_eq!(cursor.render(), "1700000000:42");
    }

    #[test]
    fn test_cursor_defaults_to_zero() {
        assert_eq!(Cursor::default().render(), "0:0");
    }

    #[test]
    fn test_cursor_rejects_malformed_values() {
        for value in ["", "10", "a:1", "1:b", "1:2:3"] {
            assert!(
                Cursor::parse(value).is_err(),
                "Cursor {value} should be rejected."
            );
        }
    }

    #[test]
    fn test_cursor_from_entry_uses_recorded_position() {
        let entry = JournalEntry {
            id: 7,
            instance_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 1,
            action: Action::Updated,
            occurred_at: 1700,
            actor_id: 1,
            source: Source::Web,
            correlation_id: None,
            changes: vec![Change::number("height", None, 1.0)],
        };

        assert_eq!(Cursor::from_entry(&entry).render(), "1700:7");
    }
}
