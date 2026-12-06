use super::schemas::*;
use crate::domain::journal::{Action, Change, EntityKind, JournalService};
use crate::domain::tag::{Tag, TagRepository, ENTITY_TYPE_TREE};
use crate::domain::tree::{Tree, TreeRepository, TreeState};
use crate::domain::user::UserRepository;
use crate::infra::database::{Database, Value};
use crate::infra::nominatim::NominatimClient;
use crate::infra::queue::Queue;
use crate::infra::secrets::{get_secret_parsed, EnvVar};
use crate::services::queue_consumer::{AddPhotoMessage, UpdateTreeAddressMessage};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{fix_circumference, get_timestamp, get_unique_id};
use log::{debug, error, info, warn};
use std::collections::HashSet;
use std::sync::Arc;

const DISTANCE: f64 = 0.1; // 10 cm

pub struct TreeService {
    db: Arc<Database>,
    trees: Arc<TreeRepository>,
    tags: Arc<TagRepository>,
    users: Arc<UserRepository>,
    queue: Arc<Queue>,
    journal: Arc<JournalService>,
    nominatim: Arc<NominatimClient>,
    bot_user_id: u64,
}

impl TreeService {
    pub async fn add_trees(&self, req: AddTreeRequest) -> Result<Vec<Tree>> {
        let now = get_timestamp();

        let mut trees: Vec<Tree> = Vec::new();

        for point in &req.points {
            let tree = self.add_tree(point.lat, point.lon, &req, now).await?;
            trees.push(tree);
        }

        Ok(trees)
    }

    pub async fn get_new_trees(
        &self,
        instance_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<Tree>> {
        self.trees
            .get_recently_created(instance_id, cursor, limit)
            .await
    }

    pub async fn get_defaults(
        &self,
        instance_id: u64,
        user_id: u64,
    ) -> Result<NewTreeDefaultsResponse> {
        match self.trees.get_last_by_user(instance_id, user_id).await? {
            Some(tree) => Ok(tree.into()),

            None => Ok(NewTreeDefaultsResponse {
                species: None,
                notes: None,
                height: Some(0.0),
                circumference: Some(0.0),
                diameter: Some(0.0),
                state: Some(TreeState::Alive),
            }),
        }
    }

    pub async fn get_tree(&self, id: u64) -> Result<Tree> {
        self.trees.get(id).await?.ok_or(Error::TreeNotFound)
    }

    pub async fn get_tree_for_instance(&self, id: u64, instance_id: u64) -> Result<Tree> {
        let tree = self.get_tree(id).await?;

        if tree.instance_id != instance_id {
            return Err(Error::TreeNotFound);
        }

        Ok(tree)
    }

    pub async fn get_trees(
        &self,
        instance_id: u64,
        request: &GetTreesRequest,
        user_id: u64,
    ) -> Result<Vec<Tree>> {
        debug!("Going to find trees.");

        let mut trees = self
            .trees
            .get_by_bounds(instance_id, request.into())
            .await?;

        debug!("Found {} trees.", trees.len());

        trees.retain(Self::is_visible);

        if let Some(search) = &request.search {
            let query = SearchQuery::from_string(search);
            for tree in trees.iter_mut() {
                if !query.r#match(tree, user_id) {
                    tree.state = TreeState::Placeholder;
                    tree.circumference = Some(0.0);
                }
            }
        }

        if let Some(zoom) = request.zoom {
            if zoom < 15.0 {
                trees.retain(|t| t.state != TreeState::Placeholder);
            }
        }

        if request.search.is_some() {
            trees.sort_by(Self::compare_search_results);
        }

        debug!("Found {} visible trees.", trees.len());

        Ok(trees)
    }

    pub async fn get_stats(&self, instance_id: u64) -> Result<TreeStats> {
        let count = self.trees.count(instance_id).await?;

        info!("Serving tree stats (health check ok).");

        Ok(TreeStats { count })
    }

    pub async fn get_recently_updated(
        &self,
        instance_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<Tree>> {
        self.trees
            .get_recently_updated(instance_id, cursor, limit)
            .await
    }

    pub async fn get_liked_trees(
        &self,
        instance_id: u64,
        user_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<(Tree, u64)>> {
        self.trees
            .get_liked_by_user(instance_id, user_id, cursor, limit)
            .await
    }

    pub async fn move_tree(
        &self,
        instance_id: u64,
        tree_id: u64,
        user_id: u64,
        lat: f64,
        lon: f64,
    ) -> Result<Tree> {
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        self.trees.r#move(&tree, lat, lon, user_id).await?;

        info!("Tree {tree_id} moved to ({lat},{lon})");

        self.users.touch_last_active(user_id).await?;

        self.get_tree(tree_id).await
    }

    pub async fn replace_tree(&self, req: ReplaceTreeRequest) -> Result<Vec<Tree>> {
        let now = get_timestamp();

        let old = self.get_tree_for_instance(req.id, req.instance_id).await?;

        let new = Tree {
            id: get_unique_id()?,
            instance_id: req.instance_id,
            lat: old.lat,
            lon: old.lon,
            species: req.species.clone(),
            notes: req.notes.clone(),
            height: req.height,
            circumference: fix_circumference(req.circumference),
            diameter: req.diameter,
            state: req.state,
            added_at: now,
            added_by: req.user_id,
            updated_at: now,
            updated_by: req.user_id,
            year: req.year,
            address: old.address.clone(),
            replaces: Some(old.id),
            ..Default::default()
        };

        let correlation = get_unique_id()?.to_string();

        self.trees.add_linked(&new, Some(&correlation)).await?;
        self.trees
            .replace(old.id, new.id, req.user_id, Some(&correlation))
            .await?;

        // Move tags; the target keeps its value on a key collision.
        let dropped = self.tags.move_all(ENTITY_TYPE_TREE, old.id, new.id).await?;

        self.log_dropped_tags(&dropped, new.id).await?;

        self.schedule_files(new.id, req.files.clone()).await?;
        self.users.increment_tree_count(req.user_id).await?;

        info!(
            "Tree {} added as a replacement for tree {} by {}",
            new.id, req.id, req.user_id
        );

        let trees: Vec<Tree> = vec![
            Tree {
                state: TreeState::Replaced,
                replaced_by: Some(new.id),
                ..old
            },
            new,
        ];

        Ok(trees)
    }

    pub async fn update_circumference(
        &self,
        instance_id: u64,
        tree_id: u64,
        value: f64,
        user_id: u64,
    ) -> Result<Tree> {
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        info!("User {user_id} setting circumference for tree {tree_id} to {value}.");

        let mut new_tree = tree.clone();
        new_tree.circumference = Some(value);
        new_tree.circumference_updated_at = get_timestamp();

        let updated = self.trees.update(&new_tree, user_id).await?;

        self.users.touch_last_active(user_id).await?;

        Ok(updated)
    }

    pub async fn update_diameter(
        &self,
        instance_id: u64,
        tree_id: u64,
        value: f64,
        user_id: u64,
    ) -> Result<Tree> {
        // Validate that tree exists.
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        info!("User {user_id} setting diameter for tree {tree_id} to {value}.");

        let is_confirmation = tree.diameter == Some(value);

        let mut new_tree = tree.clone();
        new_tree.diameter = Some(value);
        new_tree.diameter_updated_at = get_timestamp();

        let updated = self.trees.update(&new_tree, user_id).await?;

        if is_confirmation {
            self.journal
                .record(
                    EntityKind::Tree,
                    tree_id,
                    Action::Confirmed,
                    user_id,
                    None,
                    vec![Change::number("diameter", Some(value), value)],
                )
                .await?;
        }

        self.users.touch_last_active(user_id).await?;

        Ok(updated)
    }

    pub async fn update_height(
        &self,
        instance_id: u64,
        tree_id: u64,
        value: f64,
        user_id: u64,
    ) -> Result<Tree> {
        // Make sure the tree exists.
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        info!("User {user_id} setting height for tree {tree_id} to {value}.");

        let is_confirmation = tree.height == Some(value);

        let mut new_tree = tree.clone();
        new_tree.height = Some(value);
        new_tree.height_updated_at = get_timestamp();

        let updated = self.trees.update(&new_tree, user_id).await?;

        if is_confirmation {
            self.journal
                .record(
                    EntityKind::Tree,
                    tree_id,
                    Action::Confirmed,
                    user_id,
                    None,
                    vec![Change::number("height", Some(value), value)],
                )
                .await?;
        }

        self.users.touch_last_active(user_id).await?;

        Ok(updated)
    }

    pub async fn update_species(
        &self,
        instance_id: u64,
        tree_id: u64,
        species: String,
        user_id: u64,
    ) -> Result<Tree> {
        // Make sure the tree exists.
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        info!("User {user_id} setting species for tree {tree_id} to {species}.");

        let is_confirmation = tree.species == species;

        let updated = self
            .trees
            .update(
                &Tree {
                    species: species.clone(),
                    ..tree.clone()
                },
                user_id,
            )
            .await?;

        if is_confirmation {
            self.journal
                .record(
                    EntityKind::Tree,
                    tree_id,
                    Action::Confirmed,
                    user_id,
                    None,
                    vec![Change::text("species", Some(&species), &species)],
                )
                .await?;
        }

        self.users.touch_last_active(user_id).await?;

        Ok(updated)
    }

    pub async fn update_location(
        &self,
        instance_id: u64,
        tree_id: u64,
        lat: f64,
        lon: f64,
        user_id: u64,
    ) -> Result<Tree> {
        // Make sure the tree exists.
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        info!("User {user_id} setting location for tree {tree_id} to {lat},{lon}.");

        let is_confirmation = tree.lat == lat && tree.lon == lon;

        let updated = self
            .trees
            .update(
                &Tree {
                    lat,
                    lon,
                    ..tree.clone()
                },
                user_id,
            )
            .await?;

        if is_confirmation {
            self.journal
                .record(
                    EntityKind::Tree,
                    tree_id,
                    Action::Confirmed,
                    user_id,
                    None,
                    vec![
                        Change::number("lat", Some(lat), lat),
                        Change::number("lon", Some(lon), lon),
                    ],
                )
                .await?;
        }

        self.users.touch_last_active(user_id).await?;

        Ok(updated)
    }

    pub async fn update_state(
        &self,
        instance_id: u64,
        tree_id: u64,
        value: TreeState,
        user_id: u64,
    ) -> Result<Tree> {
        // Validate that tree exists.
        let tree = self.get_tree_for_instance(tree_id, instance_id).await?;

        info!(
            "User {user_id} setting state for tree {tree_id} to {}.",
            value.as_str()
        );

        // The update method only logs changes, but for this explicit handler
        // we need to save all data, even if no changes were made (confirm the value).
        let is_confirmation = tree.state == value;

        let updated = self
            .trees
            .update(
                &Tree {
                    state: value,
                    ..tree.clone()
                },
                user_id,
            )
            .await?;

        if is_confirmation {
            self.journal
                .record(
                    EntityKind::Tree,
                    tree_id,
                    Action::Confirmed,
                    user_id,
                    None,
                    vec![Change::text("state", Some(value.as_str()), value.as_str())],
                )
                .await?;
        }

        self.users.touch_last_active(user_id).await?;

        Ok(updated)
    }

    pub async fn update_tree(&self, instance_id: u64, req: UpdateTreeRequest) -> Result<Tree> {
        let now = get_timestamp();

        let old = self.get_tree_for_instance(req.id, instance_id).await?;

        let new = Tree {
            id: req.id,
            species: req.species.unwrap_or(old.species),
            lat: req.lat.unwrap_or(old.lat),
            lon: req.lon.unwrap_or(old.lon),
            notes: match req.notes {
                Some(value) => Some(value),
                None => old.notes,
            },
            height: match req.height {
                Some(value) => Some(value),
                None => old.height,
            },
            height_updated_at: if req.height.is_some() {
                now
            } else {
                old.height_updated_at
            },
            circumference: match fix_circumference(req.circumference) {
                Some(value) => Some(value),
                None => old.circumference,
            },
            circumference_updated_at: if req.circumference.is_some() {
                now
            } else {
                old.circumference_updated_at
            },
            diameter: match req.diameter {
                Some(value) => Some(value),
                None => old.diameter,
            },
            diameter_updated_at: if req.diameter.is_some() {
                now
            } else {
                old.diameter_updated_at
            },
            state: match req.state {
                Some(value) => value,
                None => old.state,
            },
            added_at: old.added_at,
            updated_at: now,
            updated_by: req.user_id,
            added_by: old.added_by,
            year: match req.year {
                Some(value) => Some(value),
                None => old.year,
            },
            address: match req.address {
                Some(value) => Some(value),
                None => old.address,
            },
            ..old
        };

        info!("Updating tree: {new:?}");

        let updated = self.trees.update(&new, req.user_id).await?;

        if new.address.is_none() {
            self.schedule_address_update(new.id).await?;
        }

        self.users.touch_last_active(req.user_id).await?;

        Ok(updated)
    }

    pub async fn get_top_by_height(&self, instance_id: u64) -> Result<Vec<Tree>> {
        self.trees
            .get_top_height_by_instance(instance_id, 100)
            .await
    }

    pub async fn get_top_by_diameter(&self, instance_id: u64) -> Result<Vec<Tree>> {
        self.trees
            .get_top_diameter_by_instance(instance_id, 100)
            .await
    }

    pub async fn get_top_by_circumference(&self, instance_id: u64) -> Result<Vec<Tree>> {
        self.trees
            .get_top_circumference_by_instance(instance_id, 100)
            .await
    }

    // Add photos to an existing tree.
    //
    // The files were uploaded previously and their source files
    // are stored in the main file storage.
    //
    // We don't process the files here (resize etc), just send
    // the requests to the queue.
    pub async fn add_tree_photos(
        &self,
        tree_id: u64,
        user_id: u64,
        files: Vec<String>,
    ) -> Result<()> {
        info!(
            "Received {} files from user {user_id} for tree {tree_id}.",
            files.len(),
        );

        for file in &files {
            let file_id: u64 = file.parse().map_err(|e| {
                error!("Error processing file ID {file}: {e}");
                Error::BadRequest
            })?;

            let message = AddPhotoMessage { tree_id, file_id };
            self.queue.push(&message.encode()).await?;
        }

        Ok(())
    }

    pub async fn get_mismatching_species(
        &self,
        instance_id: u64,
        cursor: Option<u64>,
        limit: u64,
    ) -> Result<Vec<Tree>> {
        let rows = match cursor {
            Some(id) => {
                self.db
                    .fetch_sql(
                        "SELECT * FROM trees WHERE instance_id = ?1 AND state <> 'gone' AND species <> 'Unknown species' AND species <> 'Unknown' AND species NOT IN (SELECT name FROM species) AND id > ?2 ORDER BY id ASC LIMIT ?3",
                        &[
                            Value::from(instance_id as i64),
                            Value::from(id as i64),
                            Value::from(limit as i64),
                        ],
                    )
                    .await?
            }
            None => {
                self.db
                    .fetch_sql(
                        "SELECT * FROM trees WHERE instance_id = ?1 AND state <> 'gone' AND species <> 'Unknown species' AND species <> 'Unknown' AND species NOT IN (SELECT name FROM species) ORDER BY id ASC LIMIT ?2",
                        &[Value::from(instance_id as i64), Value::from(limit as i64)],
                    )
                    .await?
            }
        };

        let mut records = Vec::new();

        for row in rows {
            if let Ok(packed) = Tree::from_attributes(&row) {
                records.push(packed);
            }
        }

        Ok(records)
    }

    // Resolve the street address of a tree from its coordinates.
    //
    // Returns `None` when the tree is missing or the lookup is empty.
    // The caller writes the address separately so the Nominatim call stays
    // outside any database transaction.
    pub async fn resolve_tree_address(&self, tree_id: u64) -> Result<Option<String>> {
        let Some(tree) = self.trees.get(tree_id).await? else {
            return Ok(None);
        };

        self.nominatim.get_address(tree.lat, tree.lon).await
    }

    // Write a resolved street address and record the change.
    pub async fn apply_tree_address(&self, tree_id: u64, address: &str) -> Result<()> {
        self.trees
            .update_address(tree_id, address, self.bot_user_id)
            .await
    }

    // Update addresses of all known trees.
    //
    // This is used via CLI as a maintenance task.
    pub async fn update_all_tree_addresses(&self) -> Result<()> {
        let trees = self.trees.get_with_no_address().await?;

        for tree in trees {
            self.update_single_tree_address(&tree).await?;
            self.sleep();
        }

        Ok(())
    }

    // Nominotim's usage policy requires request rate of at most 1 rps.
    // Let's wait twice as much.
    // This is a one time manually ran operation so we aren't in a hurry.
    // @docs https://operations.osmfoundation.org/policies/nominatim/
    fn sleep(&self) {
        let dur = std::time::Duration::from_secs(2);
        std::thread::sleep(dur);
    }

    async fn update_single_tree_address(&self, tree: &Tree) -> Result<()> {
        let Some(address) = self.resolve_tree_address(tree.id).await? else {
            warn!("No address for tree {}.", tree.id);
            return Ok(());
        };

        info!("Updating tree {} address to: {}", tree.id, address);

        self.apply_tree_address(tree.id, &address).await
    }

    // Log the tags that could not follow the tree replacement.
    async fn log_dropped_tags(&self, dropped: &[Tag], target_id: u64) -> Result<()> {
        if dropped.is_empty() {
            return Ok(());
        }

        let kept = self
            .tags
            .find_by_entity(ENTITY_TYPE_TREE, target_id)
            .await?;

        let keys: HashSet<&str> = kept.iter().map(|tag| tag.key.as_str()).collect();

        for tag in dropped {
            let reason = if keys.contains(tag.key.as_str()) {
                "the key is already present"
            } else {
                "the tag limit is reached"
            };

            warn!(
                "Dropped tag '{}' = '{}' from tree {} while replacing with tree {}: {}.",
                tag.key, tag.value, tag.entity_id, target_id, reason
            );
        }

        Ok(())
    }

    // Send files for attaching to the new tree.
    async fn schedule_files(&self, tree_id: u64, files: Vec<String>) -> Result<()> {
        for file in files {
            match file.parse::<u64>() {
                Ok(file_id) => {
                    info!("Scheduling file {file_id} for tree {tree_id}");

                    let message = AddPhotoMessage { tree_id, file_id };
                    self.queue.push(&message.encode()).await?;
                }

                Err(e) => {
                    error!(
                        "Error parsing file ID '{file}': {e} -- cannot attach to tree {tree_id}."
                    );
                }
            }
        }

        Ok(())
    }

    // Add a single tree.
    async fn add_tree(&self, lat: f64, lon: f64, req: &AddTreeRequest, now: u64) -> Result<Tree> {
        let tree = Tree {
            id: get_unique_id()?,
            instance_id: req.instance_id,
            lat,
            lon,
            species: req.species.clone(),
            notes: req.notes.clone(),
            height: req.height,
            circumference: fix_circumference(req.circumference),
            diameter: req.diameter,
            state: req.state,
            added_at: now,
            added_by: req.user_id,
            updated_at: now,
            updated_by: req.user_id,
            year: req.year,
            address: req.address.clone(),
            ..Default::default()
        };

        debug!(
            "Adding tree at ({}, {}) with species '{}'.",
            lat, lon, tree.species
        );

        if self
            .exists_with_coordinates(req.instance_id, tree.lat, tree.lon)
            .await?
        {
            return Err(Error::DuplicateTree);
        }

        self.trees.add(&tree).await?;

        self.schedule_address_update(tree.id).await?;
        self.schedule_files(tree.id, req.files.clone()).await?;
        self.users.increment_tree_count(req.user_id).await?;

        Ok(tree)
    }

    async fn exists_with_coordinates(&self, instance_id: u64, lat: f64, lon: f64) -> Result<bool> {
        for tree in self
            .trees
            .get_close(instance_id, lat, lon, DISTANCE)
            .await?
        {
            if tree.state != TreeState::Gone {
                debug!(
                    "Tree {} already exists at coordinates ({}, {})",
                    tree.id, lat, lon
                );
                return Ok(true);
            }
        }

        Ok(false)
    }

    async fn schedule_address_update(&self, tree_id: u64) -> Result<()> {
        let msg = UpdateTreeAddressMessage { id: tree_id };
        self.queue.push(&msg.encode()).await?;

        info!("Scheduled address update for tree {tree_id}");

        Ok(())
    }

    fn is_visible(tree: &Tree) -> bool {
        if tree.state == TreeState::Replaced || tree.state == TreeState::Error {
            return false;
        }

        true
    }

    // Order search results by height, then crown diameter, then recency.
    // Trees missing a metric sort after trees that have it.
    fn compare_search_results(a: &Tree, b: &Tree) -> std::cmp::Ordering {
        Self::compare_optional_desc(a.height, b.height)
            .then_with(|| Self::compare_optional_desc(a.diameter, b.diameter))
            .then_with(|| b.added_at.cmp(&a.added_at))
            .then_with(|| b.id.cmp(&a.id))
    }

    fn compare_optional_desc(a: Option<f64>, b: Option<f64>) -> std::cmp::Ordering {
        match (a, b) {
            (Some(a), Some(b)) => b.total_cmp(&a),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    }
}

impl Injectable for TreeService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            db: ctx.database(),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            tags: Arc::new(ctx.build::<TagRepository>()?),
            users: Arc::new(ctx.build::<UserRepository>()?),
            queue: ctx.queue(),
            journal: Arc::new(ctx.build::<JournalService>()?),
            nominatim: Arc::new(ctx.build::<NominatimClient>()?),
            bot_user_id: get_secret_parsed(EnvVar::BotUserId, 0)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::AppState;
    use crate::services::ContextExt;

    async fn setup() -> Arc<TreeService> {
        if env_logger::try_init().is_err() {
            debug!("env_logger already initialized.");
        };

        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<TreeService>()
                .expect("Error creating TreeService"),
        )
    }

    #[tokio::test]
    async fn test_get_trees() {
        let trees = setup().await;

        let request = GetTreesRequest {
            n: 0.0,
            e: 0.0,
            s: 0.0,
            w: 0.0,
            search: None,
            zoom: None,
        };

        trees
            .get_trees(1, &request, 0)
            .await
            .expect("Error getting trees.");
    }

    #[tokio::test]
    async fn test_get_mismatching_species() {
        let service = setup().await;

        service
            .db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        service
            .db
            .execute_sql("DELETE FROM species", &[])
            .await
            .expect("Error clearing species.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (1, 40.1, 44.1, 'Fake Species', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (2, 40.1, 44.1, 'Another Fake', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        let first = service
            .get_mismatching_species(1, None, 1)
            .await
            .expect("Error getting mismatch.");

        assert_eq!(first.len(), 1);
        assert_eq!(first[0].id, 1);
        assert_eq!(first[0].species, "Fake Species");

        let second = service
            .get_mismatching_species(1, Some(1), 10)
            .await
            .expect("Error getting mismatch.");

        assert_eq!(second.len(), 1);
        assert_eq!(second[0].id, 2);
        assert_eq!(second[0].species, "Another Fake");
    }

    #[tokio::test]
    async fn test_update_species() {
        let service = setup().await;

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (296296, 40.1, 44.1, 'Old Species', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        let tree = service
            .update_species(1, 296296, "New Species".to_string(), 1)
            .await
            .expect("Error updating species.");

        assert_eq!(tree.species, "New Species");
    }

    #[tokio::test]
    async fn test_replace_tree_moves_tags() {
        let service = setup().await;

        service
            .db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        service
            .db
            .execute_sql("DELETE FROM tags", &[])
            .await
            .expect("Error clearing tags.");

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (4711, 40.1, 44.1, 'Old Species', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        service
            .db
            .execute_sql("INSERT INTO tags (entity_type, entity_id, key, value, added_at, added_by) VALUES ('tree', 4711, 'osm:id', '777', 1, 1)", &[])
            .await
            .expect("Error adding tag.");

        let trees = service
            .replace_tree(ReplaceTreeRequest {
                id: 4711,
                instance_id: 1,
                user_id: 1,
                circumference: None,
                diameter: None,
                height: None,
                notes: None,
                species: "New Species".to_string(),
                state: TreeState::Alive,
                year: None,
                files: Vec::new(),
            })
            .await
            .expect("Error replacing tree.");

        assert_eq!(trees.len(), 2);

        let new_id = trees[1].id;

        assert!(service
            .tags
            .find_by_entity(ENTITY_TYPE_TREE, 4711)
            .await
            .expect("Error finding tags.")
            .is_empty());

        let tags = service
            .tags
            .find_by_entity(ENTITY_TYPE_TREE, new_id)
            .await
            .expect("Error finding tags.");

        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].key, "osm:id");
        assert_eq!(tags[0].value, "777");
    }

    #[test]
    fn test_compare_search_results_orders_by_metrics() {
        let mut trees = vec![
            Tree {
                id: 1,
                height: Some(10.0),
                diameter: Some(5.0),
                added_at: 100,
                ..Default::default()
            },
            Tree {
                id: 2,
                height: Some(20.0),
                diameter: Some(1.0),
                added_at: 50,
                ..Default::default()
            },
            Tree {
                id: 3,
                height: None,
                diameter: Some(9.0),
                added_at: 200,
                ..Default::default()
            },
            Tree {
                id: 4,
                height: Some(20.0),
                diameter: Some(5.0),
                added_at: 10,
                ..Default::default()
            },
        ];

        trees.sort_by(TreeService::compare_search_results);

        let ids: Vec<u64> = trees.iter().map(|tree| tree.id).collect();

        assert_eq!(ids, vec![4, 2, 1, 3]);
    }

    #[test]
    fn test_compare_search_results_missing_height_sorts_last() {
        let mut trees = vec![
            Tree {
                id: 1,
                height: None,
                diameter: Some(100.0),
                added_at: 100,
                ..Default::default()
            },
            Tree {
                id: 2,
                height: Some(1.0),
                diameter: Some(1.0),
                added_at: 1,
                ..Default::default()
            },
        ];

        trees.sort_by(TreeService::compare_search_results);

        let ids: Vec<u64> = trees.iter().map(|tree| tree.id).collect();

        assert_eq!(ids, vec![2, 1]);
    }

    #[test]
    fn test_compare_search_results_ties_broken_by_id_desc() {
        let mut trees = vec![
            Tree {
                id: 5,
                height: Some(10.0),
                diameter: Some(5.0),
                added_at: 100,
                ..Default::default()
            },
            Tree {
                id: 6,
                height: Some(10.0),
                diameter: Some(5.0),
                added_at: 100,
                ..Default::default()
            },
        ];

        trees.sort_by(TreeService::compare_search_results);

        let ids: Vec<u64> = trees.iter().map(|tree| tree.id).collect();

        assert_eq!(ids, vec![6, 5]);
    }

    #[tokio::test]
    async fn test_update_state() {
        let service = setup().await;

        service
            .db
            .execute_sql("INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (296297, 40.1, 44.1, 'Oak', 'alive', 0, 0, 1, 1)", &[])
            .await
            .expect("Error adding tree.");

        let tree = service
            .update_state(1, 296297, TreeState::Dead, 1)
            .await
            .expect("Error updating state.");

        assert_eq!(tree.state, TreeState::Dead);
    }
}
