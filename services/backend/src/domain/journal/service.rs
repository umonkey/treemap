use super::models::{Action, Change, EntityKind, JournalChange, JournalEntry, Source};
use super::registry;
use super::repository::JournalRepository;
use crate::services::{Context, Injectable};
use crate::types::*;
use std::sync::Arc;

pub struct JournalService {
    entries: Arc<JournalRepository>,
    source: Source,
}

impl JournalService {
    pub fn new(entries: Arc<JournalRepository>, source: Source) -> Self {
        Self { entries, source }
    }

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

        let entry = JournalEntry {
            id: 0,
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

    pub async fn tree_history(
        &self,
        tree_id: u64,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<JournalChange>> {
        self.entries
            .find_changes(EntityKind::Tree, tree_id, limit, offset)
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
