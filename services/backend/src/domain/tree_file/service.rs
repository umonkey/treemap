//! Attach files to trees and manage tree thumbnails.

use super::models::TreeFile;
use super::repository::TreeFileRepository;
use crate::actions::file::FileRead;
use crate::domain::file::{File, FileKind, FileRepository};
use crate::domain::tree::TreeRepository;
use crate::domain::user::UserRepository;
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

pub struct TreeFileService {
    files: Arc<FileRepository>,
    tree_files: Arc<TreeFileRepository>,
    trees: Arc<TreeRepository>,
    users: Arc<UserRepository>,
    queue: Arc<Queue>,
    bot_user_id: u64,
}

impl TreeFileService {
    /// Attach files to a tree. Files may still be pending or processing.
    pub async fn attach(&self, tree_id: u64, user_id: u64, file_ids: Vec<u64>) -> Result<()> {
        let user = self.users.get(user_id).await?.ok_or(Error::UserNotFound)?;

        self.trees.get(tree_id).await?.ok_or(Error::TreeNotFound)?;

        for (index, file_id) in file_ids.iter().enumerate() {
            let file = self.files.get(*file_id).await?.ok_or(Error::FileNotFound)?;

            if file.is_deleted() || file.instance_id != user.instance_id {
                return Err(Error::FileNotFound);
            }

            if file.created_by != user_id {
                return Err(Error::AccessDenied);
            }

            let added = self
                .tree_files
                .add(&TreeFile {
                    id: get_unique_id()?,
                    tree_id,
                    file_id: *file_id,
                    sort_order: index as u64,
                    added_at: get_timestamp(),
                    added_by: user_id,
                    ..Default::default()
                })
                .await?;

            if added {
                self.users.increment_files_count(user_id, 1).await?;
            }
        }

        self.trees.update_images_timestamp(tree_id).await?;

        if !file_ids.is_empty() {
            let message = UpdateTreeThumbnailMessage { id: tree_id };
            self.queue.push(&message.encode()).await?;
        }

        info!(
            "Attached {} file(s) to tree {tree_id} for user {user_id}.",
            file_ids.len()
        );

        Ok(())
    }

    /// Select the best listable photo for `tree_id` and update `thumbnail_file_id`.
    pub async fn update_thumbnail(&self, tree_id: u64) -> Result<()> {
        if self.trees.get(tree_id).await?.is_none() {
            return Ok(());
        }

        let links = self.tree_files.find_by_tree(tree_id).await?;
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

    /// Return listable files attached to `tree_id`, sorted for gallery display.
    pub async fn list_files(
        &self,
        instance_id: u64,
        tree_id: u64,
        base_url: &str,
    ) -> Result<Vec<FileRead>> {
        let tree = self.trees.get(tree_id).await?.ok_or(Error::TreeNotFound)?;

        if tree.instance_id != instance_id {
            return Err(Error::TreeNotFound);
        }

        let mut files = Vec::new();
        let mut seen = HashSet::new();

        for link in self.tree_files.find_by_tree(tree_id).await? {
            if link.is_deleted() {
                continue;
            }

            if !seen.insert(link.file_id) {
                continue;
            }

            if let Some(details) = self.files.get_details(link.file_id).await? {
                if details.is_listable() {
                    files.push(FileRead::from_file_details(&details, base_url));
                }
            }
        }

        sort_tree_files(&mut files);

        Ok(files)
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

fn sort_tree_files(files: &mut [FileRead]) {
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

impl Injectable for TreeFileService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            files: Arc::new(ctx.build::<FileRepository>()?),
            tree_files: Arc::new(ctx.build::<TreeFileRepository>()?),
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

    async fn setup() -> (AppState, TreeFileService) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<TreeFileService>()
            .expect("Error creating TreeFileService.");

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
        is_visible: bool,
        created_at: u64,
        deleted_at: Option<u64>,
        ai_category: Option<&str>,
    ) {
        let files = state
            .build::<FileRepository>()
            .expect("Error creating FileRepository.");

        files
            .add(&File {
                id: file_id,
                instance_id: 1,
                kind,
                status,
                is_visible,
                created_at,
                created_by: user_id,
                deleted_at,
                ai_category: ai_category.map(str::to_string),
                ..Default::default()
            })
            .await
            .expect("Error inserting file.");
    }

    async fn link_file(state: &AppState, link_id: u64, tree_id: u64, file_id: u64, deleted: bool) {
        let links = state
            .build::<TreeFileRepository>()
            .expect("Error creating TreeFileRepository.");

        links
            .add(&TreeFile {
                id: link_id,
                tree_id,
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
        seed_file(
            &state,
            10,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            true,
            500,
            None,
            None,
        )
        .await;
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
            true,
            200,
            None,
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
            true,
            150,
            None,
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
            true,
            100,
            None,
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
            true,
            100,
            None,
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
            true,
            900,
            None,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 10, 101, 20, false).await;

        seed_file(
            &state,
            21,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            true,
            900,
            Some(100),
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 11, 101, 21, false).await;

        seed_file(
            &state,
            22,
            1,
            FileKind::Photo,
            FileStatus::Ready,
            false,
            900,
            None,
            Some("whole_tree"),
        )
        .await;
        link_file(&state, 12, 101, 22, false).await;

        seed_file(
            &state,
            23,
            1,
            FileKind::Video,
            FileStatus::Ready,
            true,
            900,
            None,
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
            true,
            900,
            None,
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
            true,
            50,
            None,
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
            .build::<TreeFileService>()
            .expect("Error creating TreeFileService.");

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
            true,
            100,
            None,
            None,
        )
        .await;

        service
            .attach(tree_id, user_id, vec![file_id])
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
