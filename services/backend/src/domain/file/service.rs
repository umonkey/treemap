//! File ticket creation and processing.

use super::models::{File, FileDetails, FileKind, FileStatus, FileVariant};
use super::repository::FileRepository;
use crate::domain::cost::{
    usd_to_micro_usd, CostRepository, COST_ENTITY_FILE, COST_REASON_PHOTO_TAGGING,
};
use crate::domain::media::{MediaEntity, MediaRepository};
use crate::infra::openrouter::OpenRouterClient;
use crate::infra::queue::Queue;
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::infra::storage::FileBucket;
use crate::services::queue_consumer::{
    ProcessFileMessage, TagImageMessage, UpdateTreeThumbnailMessage,
};
use crate::services::{Context, Injectable, ThumbnailerService};
use crate::types::{Error, Result};
use crate::utils::{get_timestamp, get_unique_id};
use log::{debug, info, warn};
use std::sync::Arc;

const SMALL_SIZE: u32 = 480;
const LARGE_SIZE: u32 = 2000;

pub struct FileService {
    files: Arc<FileRepository>,
    media: Arc<MediaRepository>,
    costs: Arc<CostRepository>,
    storage: Arc<FileBucket>,
    queue: Arc<Queue>,
    thumbnailer: Arc<ThumbnailerService>,
    openrouter: Arc<OpenRouterClient>,
    files_base_url: String,
}

impl FileService {
    /// Create a pending file record and a presigned upload URL.
    pub async fn create_ticket(
        &self,
        instance_id: u64,
        user_id: u64,
        size: u64,
        content_type: &str,
        kind: FileKind,
    ) -> Result<(u64, String)> {
        let content_type = content_type.trim().to_lowercase();

        if content_type.contains("heic") || content_type.contains("heif") {
            return Err(Error::BadRequestMessage(
                "HEIC/HEIF images are not supported. Please upload a JPEG or PNG.".to_string(),
            ));
        }

        let id = get_unique_id()?;
        let extension = extension_for_content_type(&content_type);
        let key = format!("files/{id}/original.{extension}");
        let url = self.storage.create_upload_url_at(&key).await?;

        self.files
            .add(&File {
                id,
                instance_id,
                kind,
                status: FileStatus::Pending,
                is_visible: true,
                created_at: get_timestamp(),
                created_by: user_id,
                ..Default::default()
            })
            .await?;

        self.files
            .add_variant(&FileVariant {
                file_id: id,
                name: "original".to_string(),
                key,
                mime_type: content_type,
                size_bytes: size,
                width: None,
                height: None,
                created_at: get_timestamp(),
            })
            .await?;

        info!("Created file ticket {id} for user {user_id}, size={size}.");

        Ok((id, url))
    }

    /// Mark an upload as complete and enqueue processing.
    pub async fn finish(&self, instance_id: u64, user_id: u64, id: u64) -> Result<()> {
        let file = self.files.get(id).await?.ok_or(Error::FileNotFound)?;

        if file.is_deleted() || file.instance_id != instance_id {
            return Err(Error::FileNotFound);
        }

        if file.created_by != user_id {
            return Err(Error::AccessDenied);
        }

        if file.status == FileStatus::Ready || file.status == FileStatus::Processing {
            return Ok(());
        }

        self.files
            .update_status(id, FileStatus::Processing, None)
            .await?;

        let message = ProcessFileMessage { id };
        self.queue.push(&message.encode()).await?;

        info!("File {id} finished uploading, processing queued.");

        Ok(())
    }

    pub async fn get_in_instance(&self, instance_id: u64, id: u64) -> Result<File> {
        let file = self.files.get(id).await?.ok_or(Error::FileNotFound)?;

        if file.instance_id != instance_id {
            return Err(Error::FileNotFound);
        }

        Ok(file)
    }

    pub async fn list_by_user(
        &self,
        user_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<FileDetails>> {
        let files = self.files.find_by_user(user_id, cursor, limit).await?;

        self.load_details(files).await
    }

    pub async fn list_recent(
        &self,
        instance_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<FileDetails>> {
        let files = self.files.find_recent(instance_id, cursor, limit).await?;

        self.load_details(files).await
    }

    async fn load_details(&self, files: Vec<File>) -> Result<Vec<FileDetails>> {
        let mut result = Vec::with_capacity(files.len());

        for file in files {
            let variants = self.files.get_variants(file.id).await?;
            result.push(FileDetails { file, variants });
        }

        Ok(result)
    }

    pub fn base_url(&self) -> &str {
        &self.files_base_url
    }

    /// Soft-delete a file owned by the caller.
    pub async fn delete(&self, instance_id: u64, user_id: u64, id: u64) -> Result<()> {
        let file = self.files.get(id).await?.ok_or(Error::FileNotFound)?;

        if file.is_deleted() || file.instance_id != instance_id {
            return Err(Error::FileNotFound);
        }

        if file.created_by != user_id {
            return Err(Error::AccessDenied);
        }

        self.files
            .mark_deleted(id, user_id, get_timestamp())
            .await?;

        self.enqueue_thumbnail_updates(id).await?;

        info!("File {id} deleted by user {user_id}.");

        Ok(())
    }

    /// Process an uploaded original into `small` and `large` JPEG variants.
    pub async fn process(&self, id: u64) -> Result<()> {
        let file = match self.files.get(id).await? {
            Some(file) => file,
            None => return Ok(()),
        };

        if file.status == FileStatus::Ready || file.is_deleted() {
            return Ok(());
        }

        let original = self
            .files
            .get_variant(id, "original")
            .await?
            .ok_or(Error::FileNotFound)?;

        let body = self.storage.read_file_at(&original.key).await?;

        match self.process_body(id, &body).await {
            Ok(()) => {
                self.files
                    .update_status(id, FileStatus::Ready, Some(get_timestamp()))
                    .await?;

                info!("File {id} processed and ready.");

                if file.kind == FileKind::Photo {
                    if self.openrouter.is_configured() {
                        let message = TagImageMessage { id };
                        self.queue.push(&message.encode()).await?;
                    } else {
                        self.enqueue_thumbnail_updates(id).await?;
                    }
                }

                Ok(())
            }

            Err(error) => {
                self.files
                    .update_status(id, FileStatus::Failed, None)
                    .await?;

                Err(error)
            }
        }
    }

    async fn process_body(&self, id: u64, body: &[u8]) -> Result<()> {
        let (small, small_width, small_height) = self.thumbnailer.variant(body, SMALL_SIZE)?;
        let (large, large_width, large_height) = self.thumbnailer.variant(body, LARGE_SIZE)?;

        let original = self.thumbnailer.decode(body)?;

        let small_key = format!("files/{id}/small.jpg");
        let large_key = format!("files/{id}/large.jpg");

        self.storage.write_file_at(&small_key, &small, true).await?;

        self.storage.write_file_at(&large_key, &large, true).await?;

        let now = get_timestamp();

        self.files
            .add_variant(&FileVariant {
                file_id: id,
                name: "small".to_string(),
                key: small_key,
                mime_type: "image/jpeg".to_string(),
                size_bytes: small.len() as u64,
                width: Some(small_width),
                height: Some(small_height),
                created_at: now,
            })
            .await?;

        self.files
            .add_variant(&FileVariant {
                file_id: id,
                name: "large".to_string(),
                key: large_key,
                mime_type: "image/jpeg".to_string(),
                size_bytes: large.len() as u64,
                width: Some(large_width),
                height: Some(large_height),
                created_at: now,
            })
            .await?;

        self.files
            .update_variant_dimensions(id, "original", original.width(), original.height())
            .await?;

        debug!("File {id} variants written.");

        Ok(())
    }

    /// Classify a ready photo via OpenRouter and persist its AI metadata.
    pub async fn tag_image(&self, id: u64) -> Result<()> {
        if !self.openrouter.is_configured() {
            return Ok(());
        }

        let file = match self.files.get(id).await? {
            Some(file) => file,
            None => return Ok(()),
        };

        if file.is_deleted()
            || file.kind != FileKind::Photo
            || file.status != FileStatus::Ready
            || file.ai_category.is_some()
        {
            return Ok(());
        }

        let small = match self.files.get_variant(id, "small").await? {
            Some(variant) => variant,
            None => return Ok(()),
        };

        let bytes = self.storage.read_file_at(&small.key).await?;
        let classification = self.openrouter.classify_image(&bytes).await?;

        let tags_json = serde_json::to_string(&classification.tags)
            .map_err(|e| Error::Io(format!("Failed to serialize AI tags for file {id}: {e}")))?;

        self.files
            .update_ai_tags(
                id,
                classification.category.as_str(),
                &tags_json,
                &classification.description,
                &classification.model,
                get_timestamp(),
            )
            .await?;

        if let Some(usd) = classification.cost {
            let micro_usd = usd_to_micro_usd(usd);

            if let Err(err) = self
                .costs
                .record(
                    file.instance_id,
                    micro_usd,
                    COST_REASON_PHOTO_TAGGING,
                    Some(COST_ENTITY_FILE),
                    Some(file.id),
                )
                .await
            {
                warn!(
                    "Failed to record image tagging cost for file {id} (instance {}): {err}",
                    file.instance_id
                );
            }
        }

        let cost = match classification.cost {
            Some(c) => format!("${c:.6}"),
            None => "unknown".to_string(),
        };

        info!(
            "File {id} tagged as {} (model={}), cost={cost}.",
            classification.category.as_str(),
            classification.model
        );

        self.enqueue_thumbnail_updates(id).await?;

        Ok(())
    }

    async fn enqueue_thumbnail_updates(&self, file_id: u64) -> Result<()> {
        let links = self.media.find_by_file(file_id).await?;

        for link in links {
            if link.entity_type != MediaEntity::Tree || link.is_deleted() {
                continue;
            }

            let message = UpdateTreeThumbnailMessage { id: link.entity_id };
            self.queue.push(&message.encode()).await?;
        }

        Ok(())
    }
}

impl Injectable for FileService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            files: Arc::new(ctx.build::<FileRepository>()?),
            media: Arc::new(ctx.build::<MediaRepository>()?),
            costs: Arc::new(ctx.build::<CostRepository>()?),
            storage: ctx.storage(),
            queue: ctx.queue(),
            thumbnailer: Arc::new(ctx.build::<ThumbnailerService>()?),
            openrouter: Arc::new(ctx.build::<OpenRouterClient>()?),
            files_base_url: get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/"),
        })
    }
}

fn extension_for_content_type(content_type: &str) -> &'static str {
    match content_type {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "video/mp4" => "mp4",
        "video/quicktime" => "mov",
        _ => "bin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<FileService> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<FileService>()
                .expect("Error creating file service."),
        )
    }

    #[tokio::test]
    async fn test_rejects_heic() {
        let service = setup().await;

        let result = service
            .create_ticket(1, 1, 100, "image/heic", FileKind::Photo)
            .await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }
}
