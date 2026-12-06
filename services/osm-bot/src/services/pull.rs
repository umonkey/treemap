//! Pulls OpenStreetMap state into the app.
//!
//! Ported from the application's `OsmReaderService`: mirror the Overpass result,
//! then reconcile each node with its mapped tree. The app API replaces direct
//! database access, so every write is a normal authenticated request and the
//! conflict rule uses the tree's `updated_at`.

use crate::domain::build_overpass_query;
use crate::domain::now_timestamp;
use crate::domain::MappingRepository;
use crate::domain::MirrorRepository;
use crate::domain::OsmTreeRecord;
use crate::domain::TreeMap;
use crate::infra::api::AddTreePayload;
use crate::infra::api::AppClient;
use crate::infra::api::LatLon;
use crate::infra::api::TreeRecord;
use crate::infra::api::UpdateTreePayload;
use crate::infra::overpass::OverpassClient;
use crate::infra::secrets::PullSource;
use anyhow::Context;
use log::info;
use log::warn;

use super::TAG_KEY;

const DEFAULT_STATE: &str = "alive";
const GONE_STATE: &str = "gone";

#[derive(Clone, Debug)]
pub struct PullConfig {
    pub source: PullSource,
}

#[derive(Clone)]
pub struct PullService {
    api: AppClient,
    overpass: OverpassClient,
    mirror: MirrorRepository,
    mapping: MappingRepository,
    config: PullConfig,
}

#[derive(Debug, Default)]
pub struct PullReport {
    pub fetched: usize,
    pub mirror_updates: usize,
    pub updated: usize,
    pub created: usize,
    pub gone: usize,
}

impl PullService {
    pub fn new(
        api: AppClient,
        overpass: OverpassClient,
        mirror: MirrorRepository,
        mapping: MappingRepository,
        config: PullConfig,
    ) -> Self {
        Self {
            api,
            overpass,
            mirror,
            mapping,
            config,
        }
    }

    pub async fn run(&self, dry_run: bool) -> anyhow::Result<PullReport> {
        let mut report = PullReport::default();
        let sync_start = now_timestamp();
        let query = match &self.config.source {
            PullSource::Region(region) => MirrorRepository::build_region_query(region),
            PullSource::Bbox(bbox) => build_overpass_query(*bbox),
        };
        let nodes = self.overpass.query(&query).await?;

        report.fetched = nodes.len();

        for mut node in nodes {
            node.last_seen_at = Some(sync_start);
            node.visible = true;

            let changed = match self.mirror.get(node.id).await? {
                Some(old) => old.version != node.version || !old.visible,
                None => true,
            };

            if changed {
                report.mirror_updates += 1;
            }

            self.mirror.upsert(&node).await?;
        }

        let nodes = match &self.config.source {
            PullSource::Region(_) => {
                self.mirror.mark_invisible_before(sync_start).await?;
                self.mirror.all().await?
            }
            PullSource::Bbox(bbox) => {
                self.mirror
                    .mark_invisible_before_in_bbox(sync_start, *bbox)
                    .await?;
                self.mirror.all_in_bbox(*bbox).await?
            }
        };

        for node in nodes {
            match self.mapping.get_by_osm(node.id).await? {
                Some(mapping) => {
                    self.reconcile(&mapping, &node, dry_run, &mut report)
                        .await?
                }
                None => self.create(&node, dry_run, &mut report).await?,
            }
        }

        info!(
            "Pull: {} nodes fetched, {} mirror updates, {} updated, {} created, {} marked gone.",
            report.fetched, report.mirror_updates, report.updated, report.created, report.gone
        );

        Ok(report)
    }

    async fn reconcile(
        &self,
        mapping: &TreeMap,
        node: &OsmTreeRecord,
        dry_run: bool,
        report: &mut PullReport,
    ) -> anyhow::Result<()> {
        let Some(tree) = self.api.get_tree(mapping.tree_id).await? else {
            warn!(
                "Tree {} mapped to OSM node {} no longer exists; dropping the mapping.",
                mapping.tree_id, mapping.osm_id
            );

            if !dry_run {
                self.mapping.remove_by_osm(mapping.osm_id).await?;
            }

            return Ok(());
        };

        if is_removed_state(&tree.state) {
            return Ok(());
        }

        if !node.visible {
            if dry_run {
                info!(
                    "[dry-run] would mark tree {} gone because OSM node {} was deleted.",
                    mapping.tree_id, mapping.osm_id
                );

                return Ok(());
            }

            self.api.set_state(mapping.tree_id, GONE_STATE).await?;

            report.gone += 1;
            info!(
                "Tree {} marked gone because OSM node {} was deleted.",
                mapping.tree_id, mapping.osm_id
            );

            return Ok(());
        }

        if node.version <= mapping.version {
            return Ok(());
        }

        let payload = select_update(node, &tree, mapping.last_sync_at);

        if dry_run {
            info!(
                "[dry-run] would update tree {} from OSM node {} (version {} > {}).",
                mapping.tree_id, mapping.osm_id, node.version, mapping.version
            );

            return Ok(());
        }

        let updated = self.api.update_tree(mapping.tree_id, &payload).await?;

        self.mapping
            .upsert(&TreeMap {
                version: node.version,
                last_sync_at: updated.updated_at,
                ..mapping.clone()
            })
            .await?;

        report.updated += 1;
        info!(
            "Tree {} updated from OSM node {} (version {} > {}).",
            mapping.tree_id, mapping.osm_id, node.version, mapping.version
        );

        Ok(())
    }

    async fn create(
        &self,
        node: &OsmTreeRecord,
        dry_run: bool,
        report: &mut PullReport,
    ) -> anyhow::Result<()> {
        if !node.visible {
            return Ok(());
        }

        if dry_run {
            info!("[dry-run] would create a tree for OSM node {}.", node.id);

            return Ok(());
        }

        let payload = AddTreePayload {
            points: vec![LatLon {
                lat: node.lat,
                lon: node.lon,
            }],
            species: node.get_species(),
            notes: None,
            height: node.height,
            circumference: node.circumference,
            diameter: node.diameter_crown,
            state: DEFAULT_STATE.to_string(),
            year: None,
            address: None,
            files: Vec::new(),
        };
        let trees = self.api.create_tree(&payload).await?;
        let tree = trees
            .trees
            .first()
            .context("The app did not return the created tree")?;
        let tree_id = tree.numeric_id()?;

        self.api
            .set_tag(tree_id, TAG_KEY, &node.id.to_string())
            .await?;

        self.mapping
            .upsert(&TreeMap {
                osm_id: node.id,
                tree_id,
                version: node.version,
                last_sync_at: tree.updated_at,
                visible: true,
            })
            .await?;

        report.created += 1;
        info!("Tree {tree_id} added from OSM node {}.", node.id);

        Ok(())
    }
}

/// Chooses what to send back to the app.
///
/// When the tree changed locally since the last sync, only coordinates travel
/// from OSM; attributes are left to the local editor. Otherwise every supported
/// field is applied.
pub fn select_update(
    node: &OsmTreeRecord,
    tree: &TreeRecord,
    last_sync_at: u64,
) -> UpdateTreePayload {
    let has_local_edits = tree.updated_at > last_sync_at;
    let mut payload = UpdateTreePayload {
        lat: Some(node.lat),
        lon: Some(node.lon),
        ..Default::default()
    };

    if !has_local_edits {
        payload.species = Some(node.get_species());
        payload.height = node.height;
        payload.circumference = node.circumference;
        payload.diameter = node.diameter_crown;
    }

    payload
}

fn is_removed_state(state: &str) -> bool {
    state == GONE_STATE || state == "replaced"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node() -> OsmTreeRecord {
        OsmTreeRecord {
            id: 10,
            lat: 40.1,
            lon: 44.1,
            species: Some("Platanus orientalis".to_string()),
            height: Some(6.0),
            circumference: Some(1.0),
            diameter_crown: Some(3.0),
            visible: true,
            version: 2,
            ..Default::default()
        }
    }

    fn tree(updated_at: u64) -> TreeRecord {
        TreeRecord {
            id: "5".to_string(),
            lat: 40.0,
            lon: 44.0,
            species: "Platanus orientalis".to_string(),
            height: Some(1.0),
            circumference: Some(1.0),
            diameter: Some(1.0),
            state: "alive".to_string(),
            added_at: 0,
            updated_at,
            tags: Vec::new(),
        }
    }

    #[test]
    fn applies_all_fields_without_local_edits() {
        let payload = select_update(&node(), &tree(100), 100);

        assert_eq!(payload.lat, Some(40.1));
        assert_eq!(payload.lon, Some(44.1));
        assert_eq!(payload.species.as_deref(), Some("Platanus orientalis"));
        assert_eq!(payload.height, Some(6.0));
        assert_eq!(payload.diameter, Some(3.0));
    }

    #[test]
    fn applies_only_coordinates_with_local_edits() {
        let payload = select_update(&node(), &tree(101), 100);

        assert_eq!(payload.lat, Some(40.1));
        assert_eq!(payload.lon, Some(44.1));
        assert_eq!(payload.species, None);
        assert_eq!(payload.height, None);
        assert_eq!(payload.circumference, None);
        assert_eq!(payload.diameter, None);
    }

    #[test]
    fn treats_gone_and_replaced_as_removed() {
        assert!(is_removed_state("gone"));
        assert!(is_removed_state("replaced"));
        assert!(!is_removed_state("alive"));
    }
}
