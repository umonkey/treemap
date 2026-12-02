//! This module reads data from OSM and pulls changes to our local trees.
//!
//! The process has two steps:
//!
//! (1) Create a mirror of the current state of trees in OSM.  Use Overpass
//! to find all trees within configured boundaries, store their data in the
//! osm_trees table, which serves as a cache.  Deleted nodes are marked as
//! invisible.  The data includes node version and update timestamp to use
//! in conflict resolution.
//!
//! (2) Use the osm_trees table data to add new trees to our database, or
//! update existing trees that were changed on the OSM side.
//!
//! See details in docs/features/osm/pull/README.md

use crate::domain::osm::{OsmTreeRecord, OsmTreeRepository};
use crate::domain::tree::{Tree, TreeRepository, TreeState};
use crate::infra::overpass::OverpassClient;
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
use log::{debug, info};
use std::sync::Arc;

const DEFAULT_STATE: TreeState = TreeState::Alive;

pub struct OsmReaderService {
    trees: Arc<TreeRepository>,
    overpass_client: Arc<OverpassClient>,
    osm_trees: Arc<OsmTreeRepository>,
}

impl OsmReaderService {
    // Fetch all tree nodes from Overpass.
    //
    // This is network I/O, so it must run before any transaction is opened.
    pub async fn fetch_osm_nodes(&self, query: &str) -> Result<Vec<OsmTreeRecord>> {
        info!("Running OSM reader service.");

        self.overpass_client.query(query).await
    }

    // Synchronize the local mirror of OSM data.
    //
    // Puts the fetched nodes in the osm_trees table for use in the following
    // data merging steps.
    //
    // Nodes that were not in the response, but existed previously, are considered
    // deleted and are marked as visible=0. Only nodes inside the given bbox are
    // updated, so pulling one instance does not affect other instances.
    //
    // The timestamp is the fetch start, taken before the network call, so nodes
    // added to OSM while the query ran are not marked invisible by this sync.
    pub async fn apply_osm_cache(
        &self,
        nodes: &[OsmTreeRecord],
        sync_start: u64,
        bbox: [f64; 4],
    ) -> Result<()> {
        let mut updated_count = 0;

        for mut node in nodes.iter().cloned() {
            node.last_seen_at = Some(sync_start);
            node.visible = true;

            if Self::update_cache_record(&self.osm_trees, &node).await? {
                updated_count += 1;
            }
        }

        self.osm_trees
            .mark_invisible_before_in_bbox(sync_start, bbox)
            .await?;

        info!(
            "Found {} OSM nodes, had {} updates.",
            nodes.len(),
            updated_count
        );

        Ok(())
    }

    // Iterate through OSM data and apply changes to local trees.
    pub async fn update_local_trees(&self, bbox: [f64; 4], user_id: u64) -> Result<()> {
        for node in self.osm_trees.all_in_bbox(bbox).await? {
            match self.trees.get_by_osm_id(node.id).await? {
                Some(tree) => self.update_tree(tree, node, user_id).await?,
                None => self.add_tree(node, user_id).await?,
            }
        }

        Ok(())
    }

    // Pull changes to an existing tree.
    async fn update_tree(&self, tree: Tree, node: OsmTreeRecord, user_id: u64) -> Result<()> {
        if !node.visible {
            return self.delete_tree(tree, node.id, user_id).await;
        }

        // If OSM node is newer than local sync, update local tree.
        if node.version > tree.osm_version.unwrap_or(0) {
            let now = get_timestamp();
            let mut updated = tree.clone();
            updated.osm_version = Some(node.version);
            updated.last_sync_at = Some(now);

            // Merge logic: if the tree was updated locally since the last sync,
            // we only update coordinates from OSM.  Otherwise we update all tags.
            let has_local_edits = tree.updated_at > tree.last_sync_at.unwrap_or(0);

            if !has_local_edits {
                updated.lat = node.lat;
                updated.lon = node.lon;
                updated.species = node.get_species();
                updated.height = node.height;
                updated.circumference = node.circumference;
                updated.diameter = node.diameter_crown;
            } else {
                updated.lat = node.lat;
                updated.lon = node.lon;
            }

            self.trees.update(&updated, user_id).await?;

            info!(
                "Tree {} updated from OSM node {} (version {} > {}).",
                tree.id,
                node.id,
                node.version,
                tree.osm_version.unwrap_or(0)
            );
        }

        Ok(())
    }

    // Add a new tree, which is in the OSM data, but not on our side.
    async fn add_tree(&self, node: OsmTreeRecord, user_id: u64) -> Result<()> {
        // This node was deleted in OSM, no need to add on our side.
        if !node.visible {
            return Ok(());
        }

        let now = get_timestamp();

        let tree = Tree {
            id: get_unique_id()?,
            lat: node.lat,
            lon: node.lon,
            species: node.get_species(),
            height: node.height,
            circumference: node.circumference,
            diameter: node.diameter_crown,
            state: DEFAULT_STATE,
            added_at: now,
            updated_at: now,
            updated_by: user_id,
            added_by: user_id,
            osm_version: Some(node.version),
            last_sync_at: Some(now),
            ..Default::default()
        };

        self.trees.add(&tree).await?;

        self.trees.set_osm_id(tree.id, node.id, user_id).await?;

        info!("Tree {} added from OSM node {}.", tree.id, node.id);

        Ok(())
    }

    // Delete a tree that was removed from OSM.
    async fn delete_tree(&self, tree: Tree, osm_id: u64, user_id: u64) -> Result<()> {
        if tree.state != TreeState::Gone && tree.state != TreeState::Replaced {
            self.trees.mark_gone(tree.id, user_id).await?;

            info!(
                "Tree {} marked as gone because OSM node {} was deleted.",
                tree.id, osm_id
            );
        }

        Ok(())
    }

    // Update a single node in the OSM cache.
    async fn update_cache_record(repo: &OsmTreeRepository, node: &OsmTreeRecord) -> Result<bool> {
        let old_node = repo.get(node.id).await?;

        if let Some(old_node) = old_node {
            repo.update(node).await?;
            if old_node.version != node.version {
                debug!("OSM node {} updated to version {}.", node.id, node.version);
                return Ok(true);
            }
            Ok(false)
        } else {
            repo.add(node).await?;
            debug!("OSM node {} added with version {}.", node.id, node.version);
            Ok(true)
        }
    }
}

impl Injectable for OsmReaderService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            overpass_client: Arc::new(ctx.build::<OverpassClient>()?),
            osm_trees: Arc::new(ctx.build::<OsmTreeRepository>()?),
        })
    }
}
