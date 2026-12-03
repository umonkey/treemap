//! Pushes local changes to OpenStreetMap by consuming the application journal.
//!
//! The loop replaces the application's tree-table scans with an ordered feed.
//! Each entry is applied at most once: the cursor advances only after a
//! successful write, and the only non-idempotent operation, node creation, is
//! persisted as an intent before the request so a crash can be repaired.

use crate::database::BotDatabase;
use crate::domain::has_changes;
use crate::domain::now_timestamp;
use crate::domain::osm_round_coord;
use crate::domain::require_forward;
use crate::domain::CursorRepository;
use crate::domain::MappingRepository;
use crate::domain::MirrorRepository;
use crate::domain::OsmTreeRecord;
use crate::domain::PendingNode;
use crate::domain::PendingRepository;
use crate::domain::TreeMap;
use crate::infra::api::AppClient;
use crate::infra::api::Change;
use crate::infra::api::JournalEntry;
use crate::infra::api::TreeRecord;
use crate::infra::osm::format_delete_diff;
use crate::infra::osm::format_size;
use crate::infra::osm::OsmClient;
use crate::infra::osm::OsmElement;
use anyhow::Context;
use libsql::Value;
use log::debug;
use log::error;
use log::info;
use log::warn;
use std::collections::HashSet;

use super::TAG_KEY;

const JOURNAL_PAGE_SIZE: u64 = 100;
const QUEUE_READ_FACTOR: usize = 10;

const COMMENT_CREATE: &str = "Adding new trees found during surveys.";
const COMMENT_UPDATE: &str = "Updating tree attributes.";
const COMMENT_DELETE: &str = "Removing cut down and replaced trees.";

// OSM assigns version 1 to a newly created node.
const NODE_CREATE_VERSION: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushAction {
    Create,
    Update,
    Delete,
    Merge,
    Ignore,
}

impl PushAction {
    pub fn classify(entry: &JournalEntry) -> Self {
        match entry.action.as_str() {
            "created" => Self::Create,
            "updated" => Self::Update,
            "removed" | "replaced" => Self::Delete,
            "merged" => Self::Merge,
            "confirmed" | "imported" => Self::Ignore,
            _ => Self::Ignore,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PushConfig {
    pub changeset_size: usize,
    pub min_age: u64,
    pub dry_run: bool,
}

#[derive(Clone)]
pub struct PushService {
    api: AppClient,
    osm: OsmClient,
    mirror: MirrorRepository,
    mapping: MappingRepository,
    pending: PendingRepository,
    cursor: CursorRepository,
    db: BotDatabase,
    config: PushConfig,
    service_user_id: u64,
}

#[derive(Debug, Default)]
pub struct PushReport {
    pub created: usize,
    pub updated: usize,
    pub deleted: usize,
    pub merged: usize,
    pub recovered: usize,
}

/// The local state the push loop reads and writes. Grouped so the service
/// constructor stays readable.
pub struct PushState {
    pub mirror: MirrorRepository,
    pub mapping: MappingRepository,
    pub pending: PendingRepository,
    pub cursor: CursorRepository,
    pub db: BotDatabase,
}

struct Cycle {
    budget: usize,
    writes: usize,
    changeset: Option<(u64, String)>,
    dry_run: bool,
}

impl Cycle {
    fn new(config: &PushConfig) -> Self {
        Self {
            budget: config.changeset_size,
            writes: 0,
            changeset: None,
            dry_run: config.dry_run,
        }
    }

    fn exhausted(&self) -> bool {
        self.writes >= self.budget
    }
}

impl PushService {
    pub fn new(
        api: AppClient,
        osm: OsmClient,
        state: PushState,
        config: PushConfig,
        service_user_id: u64,
    ) -> Self {
        Self {
            api,
            osm,
            mirror: state.mirror,
            mapping: state.mapping,
            pending: state.pending,
            cursor: state.cursor,
            db: state.db,
            config,
            service_user_id,
        }
    }

    pub async fn run(&self) -> anyhow::Result<PushReport> {
        let mut report = PushReport::default();
        let mut cycle = Cycle::new(&self.config);

        if self.config.dry_run {
            info!("[dry-run] Crash recovery and OSM writes are skipped.");
        } else {
            self.recover(&mut report).await?;
        }

        self.drain_queue(&mut cycle, &mut report).await?;
        self.drain_journal(&mut cycle, &mut report).await?;
        self.close_changeset(&mut cycle).await?;

        info!(
            "Push: {} created, {} updated, {} deleted, {} merge repairs, {} recovered.",
            report.created, report.updated, report.deleted, report.merged, report.recovered
        );

        Ok(report)
    }

    /// Repairs node creations that OSM accepted before the bot persisted the id.
    async fn recover(&self, report: &mut PushReport) -> anyhow::Result<()> {
        for changeset in self.pending.open_changesets().await? {
            info!(
                "Recovering OSM changeset {} ({}), opened {}s ago.",
                changeset.changeset_id,
                changeset.comment,
                now_timestamp().saturating_sub(changeset.opened_at)
            );

            let elements = self
                .osm
                .download_changeset(changeset.changeset_id)
                .await
                .with_context(|| {
                    format!(
                        "Cannot download the pending OSM changeset {}",
                        changeset.changeset_id
                    )
                })?;
            let intents = self
                .pending
                .nodes_for_changeset(changeset.changeset_id)
                .await?;
            let mut matched = HashSet::new();

            for intent in &intents {
                if let Some(osm_id) = intent.osm_id {
                    self.repair(intent, osm_id).await?;

                    matched.insert(osm_id);
                    report.recovered += 1;

                    continue;
                }

                let candidates: Vec<u64> = elements
                    .iter()
                    .filter(|element| {
                        element.element_type == "node"
                            && !matched.contains(&element.id)
                            && same_coordinates(element, intent)
                    })
                    .map(|element| element.id)
                    .collect();

                match candidates.len() {
                    1 => {
                        self.repair(intent, candidates[0]).await?;

                        matched.insert(candidates[0]);
                        report.recovered += 1;
                    }
                    0 => {
                        warn!(
                            "No node in OSM changeset {} matches tree {}; queueing the create again.",
                            changeset.changeset_id, intent.tree_id
                        );

                        self.enqueue(intent.tree_id).await?;
                        self.pending.delete_node(intent.id).await?;
                    }
                    _ => {
                        error!(
                            "OSM changeset {} has several nodes at the coordinates of tree {}; manual resolution is required.",
                            changeset.changeset_id, intent.tree_id
                        );
                    }
                }
            }

            for element in &elements {
                if element.element_type == "node" && !matched.contains(&element.id) {
                    warn!(
                        "OSM node {} in changeset {} has no pending intent; leaving it alone.",
                        element.id, changeset.changeset_id
                    );
                }
            }

            self.osm.close_changeset(changeset.changeset_id).await?;
            self.pending
                .close_changeset(changeset.changeset_id, now_timestamp())
                .await?;
        }

        Ok(())
    }

    async fn repair(&self, intent: &PendingNode, osm_id: u64) -> anyhow::Result<()> {
        self.api
            .set_tag(intent.tree_id, TAG_KEY, &osm_id.to_string())
            .await?;
        self.mapping
            .upsert(&TreeMap {
                osm_id,
                tree_id: intent.tree_id,
                version: NODE_CREATE_VERSION,
                last_sync_at: 0,
                visible: true,
            })
            .await?;
        self.pending.delete_node(intent.id).await?;

        info!("Recovered OSM node {osm_id} for tree {}.", intent.tree_id);

        Ok(())
    }

    /// Creates nodes for trees the app reports as untagged.
    async fn drain_queue(&self, cycle: &mut Cycle, report: &mut PushReport) -> anyhow::Result<()> {
        let limit = (self.config.changeset_size * QUEUE_READ_FACTOR).max(1) as i64;
        let rows = self
            .db
            .fetch(
                "SELECT tree_id FROM push_queue ORDER BY queued_at, tree_id LIMIT ?",
                vec![Value::from(limit)],
            )
            .await?;

        for row in rows {
            if cycle.exhausted() {
                break;
            }

            let tree_id = row.integer("tree_id")? as u64;
            let Some(tree) = self.api.get_tree(tree_id).await? else {
                self.dequeue(tree_id).await?;

                continue;
            };

            if tree.osm_id()?.is_some() || !is_existing_state(&tree.state) {
                self.dequeue(tree_id).await?;

                continue;
            }

            if is_too_young(&tree, self.config.min_age) {
                continue;
            }

            self.create_node(&tree, cycle, report).await?;
            self.dequeue(tree_id).await?;
        }

        Ok(())
    }

    async fn drain_journal(
        &self,
        cycle: &mut Cycle,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        loop {
            if cycle.exhausted() {
                break;
            }

            let position = self.cursor.get_or_start().await?;
            let page = self
                .api
                .list_journal(&position.render(), JOURNAL_PAGE_SIZE)
                .await?;

            if page.entries.is_empty() {
                break;
            }

            let page_len = page.entries.len();
            let mut last = position;

            for entry in page.entries {
                if cycle.exhausted() {
                    break;
                }

                let next = entry.parsed_cursor()?;
                require_forward(&last, &next)?;

                if entry.actor_id_u64()? == self.service_user_id {
                    self.cursor.set(&next).await?;
                    last = next;

                    continue;
                }

                self.apply(&entry, cycle, report).await?;
                self.cursor.set(&next).await?;
                last = next;
            }

            if page_len < JOURNAL_PAGE_SIZE as usize {
                break;
            }
        }

        Ok(())
    }

    async fn apply(
        &self,
        entry: &JournalEntry,
        cycle: &mut Cycle,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        let tree_id = entry.entity_id_u64()?;

        match PushAction::classify(entry) {
            PushAction::Create => self.on_created(tree_id, cycle, report).await,
            PushAction::Update => self.on_updated(tree_id, cycle, report).await,
            PushAction::Delete => self.on_deleted(tree_id, cycle, report).await,
            PushAction::Merge => self.on_merged(entry, tree_id, report).await,
            PushAction::Ignore => {
                if !matches!(entry.action.as_str(), "confirmed" | "imported") {
                    debug!("Ignoring the journal action {}.", entry.action);
                }

                Ok(())
            }
        }
    }

    async fn on_created(
        &self,
        tree_id: u64,
        cycle: &mut Cycle,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        let Some(tree) = self.api.get_tree(tree_id).await? else {
            return Ok(());
        };

        if let Some(osm_id) = tree.osm_id()? {
            if self.mapping.get_by_osm(osm_id).await?.is_none() {
                self.mapping.upsert_from_tag(tree_id, osm_id).await?;
                debug!("Repaired the mapping for tree {tree_id} from its osm:id tag.");
            }

            return Ok(());
        }

        if !is_existing_state(&tree.state) {
            return Ok(());
        }

        if is_too_young(&tree, self.config.min_age) {
            self.enqueue(tree_id).await?;
            debug!("Tree {tree_id} is younger than min_age; queued for a later cycle.");

            return Ok(());
        }

        self.create_node(&tree, cycle, report).await
    }

    async fn create_node(
        &self,
        tree: &TreeRecord,
        cycle: &mut Cycle,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        let tree_id = tree.numeric_id()?;

        if cycle.dry_run {
            info!("[dry-run] would create an OSM node for tree {tree_id}.");

            return Ok(());
        }

        let changeset = self.ensure_changeset(cycle, COMMENT_CREATE).await?;
        let mut record = OsmTreeRecord::from_tree(tree, 0);
        let intent = self
            .pending
            .add_node(changeset, tree_id, record.lat, record.lon)
            .await?;

        let osm_id = match self.osm.create_node(changeset, tree_id, &record).await {
            Ok(osm_id) => osm_id,
            Err(error) => {
                warn!(
                    "Creating the OSM node for tree {tree_id} failed; the intent is kept for recovery: {error}"
                );

                return Err(error);
            }
        };

        self.pending.set_node_osm_id(intent, osm_id).await?;
        self.api
            .set_tag(tree_id, TAG_KEY, &osm_id.to_string())
            .await?;
        self.mapping
            .upsert(&TreeMap {
                osm_id,
                tree_id,
                version: NODE_CREATE_VERSION,
                last_sync_at: now_timestamp(),
                visible: true,
            })
            .await?;

        record.id = osm_id;
        record.version = NODE_CREATE_VERSION;
        record.last_seen_at = Some(now_timestamp());

        self.mirror.upsert(&record).await?;
        self.pending.delete_node(intent).await?;

        cycle.writes += 1;
        report.created += 1;
        info!("Created OSM node {osm_id} for tree {tree_id}.");

        Ok(())
    }

    async fn on_updated(
        &self,
        tree_id: u64,
        cycle: &mut Cycle,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        let Some(mapping) = self.mapping.get_by_tree(tree_id).await? else {
            return Ok(());
        };
        let Some(tree) = self.api.get_tree(tree_id).await? else {
            self.mapping.remove_by_tree(tree_id).await?;

            return Ok(());
        };
        let Some(old) = self.mirror.get(mapping.osm_id).await? else {
            debug!(
                "No mirror row for OSM node {}; waiting for the next pull.",
                mapping.osm_id
            );

            return Ok(());
        };

        let new = OsmTreeRecord::from_tree(&tree, mapping.osm_id);

        if !has_changes(&old, &new) {
            return Ok(());
        }

        if cycle.dry_run {
            info!(
                "[dry-run] would update OSM node {} from tree {tree_id}.",
                mapping.osm_id
            );

            return Ok(());
        }

        let Some(node) = self.osm.get_node(mapping.osm_id).await? else {
            self.on_node_gone(&mapping).await?;

            return Ok(());
        };

        let changeset = self.ensure_changeset(cycle, COMMENT_UPDATE).await?;
        let merged = merge_changes(node, &new);
        let Some(version) = self.osm.update_node(changeset, &merged).await? else {
            self.on_node_gone(&mapping).await?;

            return Ok(());
        };

        let refreshed = OsmTreeRecord {
            lat: new.lat,
            lon: new.lon,
            genus: new.genus,
            species: new.species,
            height: new.height,
            circumference: new.circumference,
            diameter_crown: new.diameter_crown,
            version,
            visible: true,
            last_seen_at: Some(now_timestamp()),
            ..old
        };

        self.mirror.upsert(&refreshed).await?;
        self.mapping
            .upsert(&TreeMap {
                version,
                last_sync_at: now_timestamp(),
                ..mapping
            })
            .await?;

        cycle.writes += 1;
        report.updated += 1;

        Ok(())
    }

    async fn on_deleted(
        &self,
        tree_id: u64,
        cycle: &mut Cycle,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        let Some(mapping) = self.mapping.get_by_tree(tree_id).await? else {
            return Ok(());
        };

        if cycle.dry_run {
            info!(
                "[dry-run] would delete OSM node {} for tree {tree_id}.",
                mapping.osm_id
            );

            return Ok(());
        }

        let Some(node) = self.osm.get_node(mapping.osm_id).await? else {
            self.on_node_gone(&mapping).await?;

            return Ok(());
        };

        let changeset = self.ensure_changeset(cycle, COMMENT_DELETE).await?;
        let xml = format_delete_diff(changeset, &[(node.id, node.version)]);

        self.osm.upload_diff(changeset, &xml).await?;
        self.mirror.mark_as_deleted(mapping.osm_id).await?;
        self.mapping.remove_by_osm(mapping.osm_id).await?;

        cycle.writes += 1;
        report.deleted += 1;
        info!("Deleted OSM node {} for tree {tree_id}.", mapping.osm_id);

        Ok(())
    }

    async fn on_merged(
        &self,
        entry: &JournalEntry,
        tree_id: u64,
        report: &mut PushReport,
    ) -> anyhow::Result<()> {
        match entry.change("merged_from").and_then(Change::new_u64) {
            Some(source_tree_id) => {
                if self.mapping.repoint(source_tree_id, tree_id).await? {
                    report.merged += 1;
                    info!("Moved the OSM mapping from tree {source_tree_id} to tree {tree_id}.");
                }
            }
            None => {
                self.mapping.remove_by_tree(tree_id).await?;
            }
        }

        Ok(())
    }

    async fn on_node_gone(&self, mapping: &TreeMap) -> anyhow::Result<()> {
        self.mirror.mark_as_deleted(mapping.osm_id).await?;
        self.mapping.remove_by_osm(mapping.osm_id).await?;

        warn!(
            "OSM node {} is gone; dropped the mapping for tree {}.",
            mapping.osm_id, mapping.tree_id
        );

        Ok(())
    }

    async fn ensure_changeset(&self, cycle: &mut Cycle, comment: &str) -> anyhow::Result<u64> {
        let same = matches!(&cycle.changeset, Some((_, current)) if current == comment);

        if same {
            if let Some((id, _)) = cycle.changeset {
                return Ok(id);
            }
        }

        if cycle.changeset.is_some() {
            self.close_changeset(cycle).await?;
        }

        let id = self.osm.create_changeset(comment).await?;

        self.pending
            .add_changeset(id, comment, now_timestamp())
            .await?;

        cycle.changeset = Some((id, comment.to_string()));

        Ok(id)
    }

    async fn close_changeset(&self, cycle: &mut Cycle) -> anyhow::Result<()> {
        if let Some((id, _)) = cycle.changeset.take() {
            self.osm.close_changeset(id).await?;
            self.pending.close_changeset(id, now_timestamp()).await?;
        }

        Ok(())
    }

    async fn enqueue(&self, tree_id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                "INSERT INTO push_queue (tree_id, queued_at) VALUES (?, ?) \
                 ON CONFLICT(tree_id) DO NOTHING",
                vec![
                    Value::from(tree_id as i64),
                    Value::from(now_timestamp() as i64),
                ],
            )
            .await?;

        Ok(())
    }

    async fn dequeue(&self, tree_id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                "DELETE FROM push_queue WHERE tree_id = ?",
                vec![Value::from(tree_id as i64)],
            )
            .await?;

        Ok(())
    }
}

fn is_existing_state(state: &str) -> bool {
    !matches!(state, "gone" | "stump" | "replaced")
}

fn is_too_young(tree: &TreeRecord, min_age: u64) -> bool {
    tree.added_at > now_timestamp().saturating_sub(min_age)
}

fn same_coordinates(element: &OsmElement, intent: &PendingNode) -> bool {
    osm_round_coord(element.lat) == osm_round_coord(intent.lat)
        && osm_round_coord(element.lon) == osm_round_coord(intent.lon)
}

/// Applies the tree's values onto the node returned by OSM, keeping every other
/// tag the mapper set.
fn merge_changes(node: OsmElement, tree: &OsmTreeRecord) -> OsmElement {
    let mut node = node;

    node.lat = tree.lat;
    node.lon = tree.lon;
    node.tags.insert("natural".to_string(), "tree".to_string());

    if let Some(value) = &tree.genus {
        node.tags.insert("genus".to_string(), value.to_string());
    }

    if let Some(value) = &tree.species {
        node.tags.insert("species".to_string(), value.to_string());
    }

    if let Some(value) = tree.height {
        if value > 0.0 {
            node.tags.insert("height".to_string(), format_size(value));
        }
    }

    if let Some(value) = tree.circumference {
        if value > 0.0 {
            node.tags
                .insert("circumference".to_string(), format_size(value));
        }
    }

    if let Some(value) = tree.diameter_crown {
        if value > 0.0 {
            node.tags
                .insert("diameter_crown".to_string(), format_size(value));
        }
    }

    if let Some(value) = &tree.image {
        node.tags.insert("image".to_string(), value.to_string());
    }

    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn entry(action: &str, changes: Vec<Change>) -> JournalEntry {
        JournalEntry {
            cursor: "10:5".to_string(),
            entity_id: "30".to_string(),
            action: action.to_string(),
            actor_id: "9".to_string(),
            changes,
        }
    }

    fn tree(added_at: u64) -> TreeRecord {
        TreeRecord {
            id: "30".to_string(),
            lat: 40.0,
            lon: 44.0,
            species: "Platanus orientalis".to_string(),
            height: Some(6.0),
            circumference: None,
            diameter: None,
            state: "alive".to_string(),
            added_at,
            updated_at: 0,
            tags: Vec::new(),
        }
    }

    fn intent(lat: f64, lon: f64) -> PendingNode {
        PendingNode {
            id: 1,
            tree_id: 30,
            lat,
            lon,
            osm_id: None,
        }
    }

    fn element(id: u64, lat: f64, lon: f64) -> OsmElement {
        OsmElement {
            element_type: "node".to_string(),
            id,
            lat,
            lon,
            timestamp: String::new(),
            version: 1,
            changeset: 7,
            user: String::new(),
            uid: 0,
            tags: HashMap::new(),
        }
    }

    #[test]
    fn dispatches_every_journal_action() {
        assert_eq!(
            PushAction::classify(&entry("created", vec![])),
            PushAction::Create
        );
        assert_eq!(
            PushAction::classify(&entry("updated", vec![])),
            PushAction::Update
        );
        assert_eq!(
            PushAction::classify(&entry("removed", vec![])),
            PushAction::Delete
        );
        assert_eq!(
            PushAction::classify(&entry("replaced", vec![])),
            PushAction::Delete
        );
        assert_eq!(
            PushAction::classify(&entry("merged", vec![])),
            PushAction::Merge
        );
        assert_eq!(
            PushAction::classify(&entry("confirmed", vec![])),
            PushAction::Ignore
        );
        assert_eq!(
            PushAction::classify(&entry("imported", vec![])),
            PushAction::Ignore
        );
        assert_eq!(
            PushAction::classify(&entry("bogus", vec![])),
            PushAction::Ignore
        );
    }

    #[test]
    fn parses_the_merge_source_from_the_changes() {
        let entry = entry(
            "merged",
            vec![Change {
                field: "merged_from".to_string(),
                old: None,
                new: Some(serde_json::json!(31)),
            }],
        );

        assert_eq!(
            entry.change("merged_from").and_then(Change::new_u64),
            Some(31)
        );
    }

    #[test]
    fn matches_created_nodes_by_rounded_coordinates() {
        let pending = intent(40.123456789, 44.123456789);

        assert!(same_coordinates(
            &element(10, 40.1234567891, 44.1234567891),
            &pending
        ));
        assert!(!same_coordinates(&element(10, 40.2, 44.2), &pending));
    }

    #[test]
    fn min_age_gate_holds_new_trees() {
        let now = now_timestamp();

        assert!(is_too_young(&tree(now), 3600));
        assert!(!is_too_young(&tree(now.saturating_sub(7200)), 3600));
    }

    #[test]
    fn merge_keeps_foreign_tags_and_skips_zero_sizes() {
        let mut node = element(10, 41.0, 45.0);
        node.tags
            .insert("name".to_string(), "Old plane".to_string());
        node.tags.insert("height".to_string(), "1".to_string());

        let record = OsmTreeRecord {
            lat: 40.5,
            lon: 44.5,
            genus: Some("Platanus".to_string()),
            species: Some("Platanus orientalis".to_string()),
            height: Some(6.5),
            circumference: Some(0.0),
            ..Default::default()
        };

        let merged = merge_changes(node, &record);

        assert_eq!(merged.lat, 40.5);
        assert_eq!(merged.lon, 44.5);
        assert_eq!(
            merged.tags.get("name").map(String::as_str),
            Some("Old plane")
        );
        assert_eq!(merged.tags.get("height").map(String::as_str), Some("6.5"));
        assert_eq!(
            merged.tags.get("genus").map(String::as_str),
            Some("Platanus")
        );
        assert!(!merged.tags.contains_key("circumference"));
    }

    #[test]
    fn merge_writes_a_bare_metre_value() {
        let mut node = element(10, 40.0, 44.0);
        node.tags.insert("height".to_string(), "15m".to_string());
        node.tags
            .insert("circumference".to_string(), "2.72m".to_string());

        let record = OsmTreeRecord {
            lat: 40.0,
            lon: 44.0,
            height: Some(15.0),
            circumference: Some(2.72),
            ..Default::default()
        };

        let merged = merge_changes(node, &record);

        assert_eq!(merged.tags.get("height").map(String::as_str), Some("15"));
        assert_eq!(
            merged.tags.get("circumference").map(String::as_str),
            Some("2.72")
        );
    }
}
