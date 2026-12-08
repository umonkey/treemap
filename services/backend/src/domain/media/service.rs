//! Attach files to domain entities, list media, and manage tree thumbnails.

use super::models::{Media, MediaEntity};
use super::repository::MediaRepository;
use crate::actions::file::FileRead;
use crate::domain::alert::{Alert, AlertRepository};
use crate::domain::file::{File, FileKind, FileRepository};
use crate::domain::journal::{Action, Change, EntityKind, JournalService};
use crate::domain::tree::TreeRepository;
use crate::domain::user::UserRepository;
use crate::domain::water::WaterRepository;
use crate::infra::queue::Queue;
use crate::infra::secrets::{get_secret_parsed, EnvVar};
use crate::services::queue_consumer::UpdateTreeThumbnailMessage;
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::{get_timestamp, get_unique_id};
use log::info;
use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::Arc;

const MAX_ALERT_PHOTOS: usize = 10;
const MAX_DESCRIPTION_LEN: usize = 2000;

pub struct MediaService {
    alerts: Arc<AlertRepository>,
    files: Arc<FileRepository>,
    journal: Arc<JournalService>,
    media: Arc<MediaRepository>,
    sources: Arc<WaterRepository>,
    trees: Arc<TreeRepository>,
    users: Arc<UserRepository>,
    queue: Arc<Queue>,
    bot_user_id: u64,
}

impl MediaService {
    /// Attach files to an entity. Files may still be pending or processing.
    pub async fn attach(
        &self,
        instance_id: u64,
        entity_type: MediaEntity,
        entity_id: u64,
        user_id: u64,
        file_ids: Vec<u64>,
    ) -> Result<()> {
        self.require_entity(instance_id, entity_type, entity_id)
            .await?;

        self.validate_owned_files(instance_id, user_id, &file_ids)
            .await?;

        for (index, file_id) in file_ids.iter().enumerate() {
            let added = self
                .media
                .add(&Media {
                    id: get_unique_id()?,
                    entity_type,
                    entity_id,
                    file_id: *file_id,
                    sort_order: index as u64,
                    added_at: get_timestamp(),
                    added_by: user_id,
                    deleted_at: None,
                    deleted_by: None,
                })
                .await?;

            if added && entity_type == MediaEntity::Tree {
                self.users.increment_files_count(user_id, 1).await?;
            }
        }

        if entity_type == MediaEntity::Tree {
            self.trees.update_images_timestamp(entity_id).await?;

            if !file_ids.is_empty() {
                let message = UpdateTreeThumbnailMessage { id: entity_id };
                self.queue.push(&message.encode()).await?;
            }
        }

        info!(
            "Attached {} file(s) to {} {entity_id} for user {user_id}.",
            file_ids.len(),
            entity_type.as_str()
        );

        Ok(())
    }

    /// Create a web alert and attach the caller's files.
    pub async fn create_alert(
        &self,
        instance_id: u64,
        user_id: u64,
        lat: f64,
        lon: f64,
        description: String,
        files: Vec<String>,
    ) -> Result<Alert> {
        let description = normalize_description(&description)?;

        if !lat.is_finite()
            || !lon.is_finite()
            || !(-90.0..=90.0).contains(&lat)
            || !(-180.0..=180.0).contains(&lon)
        {
            return Err(Error::BadRequestMessage(
                "Alert coordinates are out of range.".to_string(),
            ));
        }

        if files.is_empty() {
            return Err(Error::BadRequestMessage(
                "At least one photo is required.".to_string(),
            ));
        }

        if files.len() > MAX_ALERT_PHOTOS {
            return Err(Error::BadRequestMessage(format!(
                "At most {MAX_ALERT_PHOTOS} photos are allowed."
            )));
        }

        let mut file_ids: Vec<u64> = Vec::new();

        for file in &files {
            let file_id: u64 = file
                .parse()
                .map_err(|_| Error::BadRequestMessage(format!("Invalid file id: {file}")))?;

            if !file_ids.contains(&file_id) {
                file_ids.push(file_id);
            }
        }

        self.validate_owned_files(instance_id, user_id, &file_ids)
            .await?;

        let alert = self
            .alerts
            .create(instance_id, user_id, lat, lon, &description)
            .await?;

        for (index, file_id) in file_ids.iter().enumerate() {
            self.media
                .add(&Media {
                    id: get_unique_id()?,
                    entity_type: MediaEntity::Alert,
                    entity_id: alert.id,
                    file_id: *file_id,
                    sort_order: index as u64,
                    added_at: get_timestamp(),
                    added_by: user_id,
                    deleted_at: None,
                    deleted_by: None,
                })
                .await?;
        }

        self.journal
            .record(
                EntityKind::Alert,
                alert.id,
                Action::Created,
                user_id,
                None,
                vec![
                    Change::number("lat", None, lat),
                    Change::number("lon", None, lon),
                    Change::text("description", None, &description),
                ],
            )
            .await?;

        info!(
            "Alert {} created by user {user_id} with {} photos.",
            alert.id,
            file_ids.len()
        );

        Ok(alert)
    }

    /// Select the best listable photo for `tree_id` and update `thumbnail_file_id`.
    pub async fn update_thumbnail(&self, tree_id: u64) -> Result<()> {
        if self.trees.get(tree_id).await?.is_none() {
            return Ok(());
        }

        let links = self
            .media
            .find_by_entity(MediaEntity::Tree, tree_id)
            .await?;
        let mut best: Option<File> = None;

        for link in links {
            if link.is_deleted() {
                continue;
            }

            let Some(file) = self.files.get(link.file_id).await? else {
                continue;
            };

            if file.kind != FileKind::Photo || !file.is_listable() {
                continue;
            }

            let is_better = best
                .as_ref()
                .is_none_or(|current| thumbnail_sort_key(&file) > thumbnail_sort_key(current));

            if is_better {
                best = Some(file);
            }
        }

        let file_id = best.map(|file| file.id);

        self.trees
            .set_thumbnail(tree_id, file_id, self.bot_user_id)
            .await
    }

    /// Return listable files attached to `(entity_type, entity_id)`.
    pub async fn list_files(
        &self,
        instance_id: u64,
        entity_type: MediaEntity,
        entity_id: u64,
        base_url: &str,
    ) -> Result<Vec<FileRead>> {
        self.require_entity(instance_id, entity_type, entity_id)
            .await?;

        let mut files = Vec::new();
        let mut seen = HashSet::new();

        for link in self.media.find_by_entity(entity_type, entity_id).await? {
            if link.is_deleted() {
                continue;
            }

            if !seen.insert(link.file_id) {
                continue;
            }

            if let Some(details) = self.files.get_details(link.file_id).await? {
                if details.is_listable() && details.file.instance_id == instance_id {
                    files.push(FileRead::from_file_details(&details, base_url));
                }
            }
        }

        if entity_type == MediaEntity::Tree {
            sort_tree_files(&mut files);
        }

        Ok(files)
    }

    async fn require_entity(
        &self,
        instance_id: u64,
        entity_type: MediaEntity,
        entity_id: u64,
    ) -> Result<()> {
        match entity_type {
            MediaEntity::Tree => {
                let tree = self
                    .trees
                    .get(entity_id)
                    .await?
                    .ok_or(Error::TreeNotFound)?;

                if tree.instance_id != instance_id {
                    return Err(Error::TreeNotFound);
                }
            }

            MediaEntity::Water => {
                let source = self
                    .sources
                    .get(entity_id)
                    .await?
                    .ok_or(Error::WaterNotFound)?;

                if source.instance_id != instance_id {
                    return Err(Error::WaterNotFound);
                }
            }

            MediaEntity::Alert => {
                let alert = self
                    .alerts
                    .get(entity_id)
                    .await?
                    .ok_or(Error::AlertNotFound)?;

                if alert.instance_id != instance_id {
                    return Err(Error::AlertNotFound);
                }
            }
        }

        Ok(())
    }

    async fn validate_owned_files(
        &self,
        instance_id: u64,
        user_id: u64,
        file_ids: &[u64],
    ) -> Result<()> {
        for file_id in file_ids {
            let file = self.files.get(*file_id).await?.ok_or(Error::FileNotFound)?;

            if file.is_deleted() || file.instance_id != instance_id {
                return Err(Error::FileNotFound);
            }

            if file.created_by != user_id {
                return Err(Error::AccessDenied);
            }
        }

        Ok(())
    }
}

fn category_rank(category: Option<&str>) -> u8 {
    match category {
        Some("whole_tree") => 0,
        Some("leaf") => 1,
        Some("fruit") => 2,
        Some("damage") => 3,
        _ => 4,
    }
}

pub fn sort_tree_files(files: &mut [FileRead]) {
    files.sort_by_key(|file| {
        (
            category_rank(file.ai_category.as_deref()),
            Reverse(file.added_at),
            Reverse(file.id.parse::<u64>().unwrap_or(0)),
        )
    });
}

fn thumbnail_sort_key(file: &File) -> (Reverse<u8>, u64, u64) {
    let priority = match file.ai_category.as_deref() {
        Some("whole_tree") => 0,
        Some("leaf") => 1,
        Some("fruit") => 2,
        _ => 3,
    };

    (Reverse(priority), file.created_at, file.id)
}

fn normalize_description(description: &str) -> Result<String> {
    let description = description.trim().to_string();

    if description.is_empty() {
        return Err(Error::BadRequestMessage(
            "Alert description is required.".to_string(),
        ));
    }

    if description.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(Error::BadRequestMessage(format!(
            "Alert description must be at most {MAX_DESCRIPTION_LEN} characters."
        )));
    }

    Ok(description)
}

impl Injectable for MediaService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            alerts: Arc::new(ctx.build::<AlertRepository>()?),
            files: Arc::new(ctx.build::<FileRepository>()?),
            journal: Arc::new(ctx.build::<JournalService>()?),
            media: Arc::new(ctx.build::<MediaRepository>()?),
            sources: Arc::new(ctx.build::<WaterRepository>()?),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            users: Arc::new(ctx.build::<UserRepository>()?),
            queue: ctx.queue(),
            bot_user_id: get_secret_parsed(EnvVar::BotUserId, 0)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::file::FileStatus;
    use crate::domain::journal::repository::JournalRepository;
    use crate::domain::journal::EntityKind;
    use crate::infra::database::Value;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> (AppState, MediaService) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<MediaService>()
            .expect("Error creating MediaService.");

        (state, service)
    }

    async fn seed_tree(state: &AppState, tree_id: u64, user_id: u64) {
        state
            .database
            .execute_sql(
                "INSERT OR IGNORE INTO users (id, email, name, picture) VALUES (?, 'u@example.com', 'User', '')",
                &[Value::from(user_id)],
            )
            .await
            .expect("Error inserting user.");

        state
            .database
            .execute_sql(
                "INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (?, 40.0, 44.0, 'Birch', 'alive', 0, 0, ?, ?)",
                &[Value::from(tree_id), Value::from(user_id), Value::from(user_id)],
            )
            .await
            .expect("Error inserting tree.");
    }

    async fn seed_file(
        state: &AppState,
        file_id: u64,
        user_id: u64,
        kind: FileKind,
        status: FileStatus,
        created_at: u64,
        ai_category: Option<&str>,
    ) {
        seed_file_full(
            state,
            File {
                id: file_id,
                instance_id: 1,
                kind,
                status,
                is_visible: true,
                created_at,
                created_by: user_id,
                ai_category: ai_category.map(str::to_string),
                ..Default::default()
            },
        )
        .await;
    }

    async fn seed_file_full(state: &AppState, file: File) {
        let files = state
            .build::<FileRepository>()
            .expect("Error creating FileRepository.");

        files.add(&file).await.expect("Error inserting file.");
    }

    async fn link_file(state: &AppState, link_id: u64, tree_id: u64, file_id: u64, deleted: bool) {
        let links = state
            .build::<MediaRepository>()
            .expect("Error creating MediaRepository.");

        links
            .add(&Media {
                id: link_id,
                entity_type: MediaEntity::Tree,
                entity_id: tree_id,
                file_id,
                sort_order: 0,
                added_at: 100,
                added_by: 1,
                deleted_at: if deleted { Some(200) } else { None },
                deleted_by: if deleted { Some(1) } else { None },
            })
            .await
            .expect("Error linking file.");
    }

    #[tokio::test]
    async fn test_update_thumbnail_missing_tree_returns_ok() {
        let (_state, service) = setup().await;

        service
            .update_thumbnail(999_999)
            .await
            .expect("Missing tree should return Ok(()).");
    }

    #[tokio::test]
    async fn test_update_thumbnail_category_priority_and_recency() {
        let (state, service) = setup().await;
        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");
        seed_tree(&state, 100, 1).await;

        // Untagged newer photo (created_at=500).
        seed_file(&state, 10, 1, FileKind::Photo, FileStatus::Ready, 500, None).await;
        link_file(&state, 1, 100, 10, false).await;

        service
            .update_thumbnail(100)
            .await
            .expect("Untagged fallback should succeed.");
        assert_eq!(
            trees
                .get(100)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            Some(10)
        );

        // Fruit (created_at=200) beats untagged (created_at=500).
        seed_file(
            &state,
            11,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            200,
            Some("fruit"),
        )
        .await;
        link_file(&state, 2, 100, 11, false).await;

        service
            .update_thumbnail(100)
            .await
            .expect("Fruit should beat untagged.");
        assert_eq!(
            trees
                .get(100)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            Some(11)
        );

        // Leaf (created_at=150) beats fruit (created_at=200).
        seed_file(
            &state,
            12,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            150,
            Some("leaf"),
        )
        .await;
        link_file(&state, 3, 100, 12, false).await;

        service
            .update_thumbnail(100)
            .await
            .expect("Leaf should beat fruit.");
        assert_eq!(
            trees
                .get(100)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            Some(12)
        );

        // Older whole_tree (created_at=100) beats leaf (created_at=150).
        seed_file(
            &state,
            13,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            100,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 4, 100, 13, false).await;

        service
            .update_thumbnail(100)
            .await
            .expect("Whole tree should beat leaf.");
        assert_eq!(
            trees
                .get(100)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            Some(13)
        );

        // Newer whole_tree (created_at=100, higher id=14) beats id=13.
        seed_file(
            &state,
            14,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            100,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 5, 100, 14, false).await;

        service
            .update_thumbnail(100)
            .await
            .expect("Higher id tie-breaker should win.");
        assert_eq!(
            trees
                .get(100)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            Some(14)
        );
    }

    #[tokio::test]
    async fn test_update_thumbnail_ignores_unlistable_and_clears_when_empty() {
        let (state, service) = setup().await;
        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");
        seed_tree(&state, 101, 1).await;

        // Pending whole_tree, deleted whole_tree, invisible whole_tree, video whole_tree, deleted link.
        seed_file(
            &state,
            20,
            1,
            FileKind::Photo,
            FileStatus::Pending,
            900,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 10, 101, 20, false).await;

        seed_file_full(
            &state,
            File {
                id: 21,
                instance_id: 1,
                kind: FileKind::Photo,
                status: FileStatus::Ready,
                is_visible: true,
                created_at: 900,
                created_by: 1,
                deleted_at: Some(100),
                ai_category: Some("whole_tree".to_string()),
                ..Default::default()
            },
        )
        .await;
        link_file(&state, 11, 101, 21, false).await;

        seed_file_full(
            &state,
            File {
                id: 22,
                instance_id: 1,
                kind: FileKind::Photo,
                status: FileStatus::Ready,
                is_visible: false,
                created_at: 900,
                created_by: 1,
                ai_category: Some("whole_tree".to_string()),
                ..Default::default()
            },
        )
        .await;
        link_file(&state, 12, 101, 22, false).await;

        seed_file(
            &state,
            23,
            1,
            FileKind::Video,
            FileStatus::Ready,
            900,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 13, 101, 23, false).await;

        seed_file(
            &state,
            24,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            900,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 14, 101, 24, true).await;

        // Only listable photo is an untagged bark photo.
        seed_file(
            &state,
            25,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            50,
            Some("bark"),
        )
        .await;
        link_file(&state, 15, 101, 25, false).await;

        service
            .update_thumbnail(101)
            .await
            .expect("Update should pick only listable photo.");
        assert_eq!(
            trees
                .get(101)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            Some(25)
        );

        // Calling again with same result should be idempotent (no new journal entry).
        let journal = state
            .build::<JournalRepository>()
            .expect("Error creating JournalRepository.");
        let before = journal
            .find_changes(EntityKind::Tree, 101, None, None)
            .await
            .expect("Error reading journal.")
            .len();

        service
            .update_thumbnail(101)
            .await
            .expect("Idempotent update should succeed.");

        let after = journal
            .find_changes(EntityKind::Tree, 101, None, None)
            .await
            .expect("Error reading journal.")
            .len();
        assert_eq!(before, after);

        // Delete the remaining photo and update again -> clears thumbnail_file_id.
        state
            .build::<FileRepository>()
            .expect("Error creating FileRepository.")
            .mark_deleted(25, 1, 1000)
            .await
            .expect("Error deleting file.");

        service
            .update_thumbnail(101)
            .await
            .expect("Clearing thumbnail should succeed.");
        assert_eq!(
            trees
                .get(101)
                .await
                .expect("Error reading tree.")
                .expect("Tree missing.")
                .thumbnail_file_id,
            None
        );
    }

    #[tokio::test]
    async fn test_attach_enqueues_update_tree_thumbnail() {
        let state = AppState::new().await.expect("Error creating app state.");
        let service = state
            .build::<MediaService>()
            .expect("Error creating MediaService.");

        let user_id = get_unique_id().expect("Error generating user id.");
        let tree_id = get_unique_id().expect("Error generating tree id.");
        let file_id = get_unique_id().expect("Error generating file id.");

        seed_tree(&state, tree_id, user_id).await;
        seed_file(
            &state,
            file_id,
            user_id,
            FileKind::Photo,
            FileStatus::Pending,
            100,
            None,
        )
        .await;

        service
            .attach(1, MediaEntity::Tree, tree_id, user_id, vec![file_id])
            .await
            .expect("Attach should succeed.");

        let message = state
            .queue
            .pop()
            .await
            .expect("Error popping queue.")
            .expect("Expected queued UpdateTreeThumbnail message.");
        assert_eq!(
            message.payload,
            UpdateTreeThumbnailMessage { id: tree_id }.encode()
        );

        state
            .queue
            .delete(&message)
            .await
            .expect("Error deleting queued message.");
    }
}
