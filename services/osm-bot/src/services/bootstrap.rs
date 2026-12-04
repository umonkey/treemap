//! Rebuilds the bot's mapping and push queue from the application on start.
//!
//! The bot's database is disposable, so every start re-derives the mapping from
//! the app's `osm:id` tags and collects trees that still need a node.

use crate::domain::now_timestamp;
use crate::domain::CursorRepository;
use crate::domain::MappingRepository;
use crate::infra::api::AppClient;
use crate::infra::database::BotDatabase;
use anyhow::Context;
use libsql::Value;
use log::info;

use super::TAG_KEY;

#[derive(Clone)]
pub struct BootstrapService {
    api: AppClient,
    mapping: MappingRepository,
    cursor: CursorRepository,
    db: BotDatabase,
}

#[derive(Debug, Default)]
pub struct BootstrapReport {
    pub mapped: usize,
    pub queued: usize,
    pub cursor_inserted: bool,
}

impl BootstrapService {
    pub fn new(
        api: AppClient,
        mapping: MappingRepository,
        cursor: CursorRepository,
        db: BotDatabase,
    ) -> Self {
        Self {
            api,
            mapping,
            cursor,
            db,
        }
    }

    pub async fn run(&self) -> anyhow::Result<BootstrapReport> {
        let mut report = BootstrapReport::default();

        self.rebuild_mapping(&mut report).await?;
        self.rebuild_queue(&mut report).await?;

        report.cursor_inserted = self.cursor.ensure_start().await?;

        info!(
            "Bootstrap: {} tagged trees mapped, {} trees queued for creation, cursor {}.",
            report.mapped,
            report.queued,
            if report.cursor_inserted {
                "initialised at 0:0"
            } else {
                "kept"
            }
        );

        Ok(report)
    }

    async fn rebuild_mapping(&self, report: &mut BootstrapReport) -> anyhow::Result<()> {
        let mut cursor: Option<String> = None;

        loop {
            let page = self.api.list_tag_values(TAG_KEY, cursor.as_deref()).await?;

            for item in &page.tags {
                let tree_id = item.tree_id.parse::<u64>().with_context(|| {
                    format!("Malformed tree id in the tag listing: {}", item.tree_id)
                })?;
                let osm_id = item
                    .value
                    .parse::<u64>()
                    .with_context(|| format!("Malformed osm:id tag value: {}", item.value))?;

                self.mapping.upsert_from_tag(tree_id, osm_id).await?;

                report.mapped += 1;
            }

            match next_page(cursor.as_deref(), page.next_cursor) {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }

        Ok(())
    }

    async fn rebuild_queue(&self, report: &mut BootstrapReport) -> anyhow::Result<()> {
        let mut cursor: Option<String> = None;

        loop {
            let page = self.api.list_untagged(TAG_KEY, cursor.as_deref()).await?;

            for id in &page.ids {
                let tree_id = id
                    .parse::<u64>()
                    .with_context(|| format!("Malformed tree id in the untagged listing: {id}"))?;

                report.queued += self.enqueue(tree_id).await? as usize;
            }

            match next_page(cursor.as_deref(), page.next_cursor) {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }

        Ok(())
    }

    async fn enqueue(&self, tree_id: u64) -> anyhow::Result<u64> {
        self.db
            .execute(
                "INSERT INTO push_queue (tree_id, queued_at) VALUES (?, ?) \
                 ON CONFLICT(tree_id) DO NOTHING",
                vec![
                    Value::from(tree_id as i64),
                    Value::from(now_timestamp() as i64),
                ],
            )
            .await
    }
}

fn next_page(current: Option<&str>, next: Option<String>) -> Option<String> {
    match next {
        Some(next) if !next.is_empty() && current != Some(next.as_str()) => Some(next),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_on_a_repeated_or_missing_cursor() {
        assert_eq!(
            next_page(None, Some("20".to_string())),
            Some("20".to_string())
        );
        assert_eq!(
            next_page(Some("10"), Some("20".to_string())),
            Some("20".to_string())
        );
        assert_eq!(next_page(Some("10"), Some("10".to_string())), None);
        assert_eq!(next_page(Some("10"), Some(String::new())), None);
        assert_eq!(next_page(Some("10"), None), None);
    }
}
