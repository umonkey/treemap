//! Handler for new file uploads.
//!
//! Creates a `files` ticket and returns a presigned upload URL.

use crate::actions::tree::FileUploadResponse;
use crate::domain::file::{FileKind, FileService};
use crate::services::*;
use crate::types::*;
use log::info;
use std::sync::Arc;

pub struct CreateUploadTicketRequest {
    pub instance_id: u64,
    pub user_id: u64,
    pub size: u64,
    pub content_type: String,
    pub kind: Option<String>,
    pub remote_addr: String,
    pub user_agent: String,
}

pub struct UploadService {
    files: Arc<FileService>,
}

impl UploadService {
    pub async fn create_upload_ticket(
        &self,
        req: CreateUploadTicketRequest,
    ) -> Result<FileUploadResponse> {
        let kind = req
            .kind
            .as_deref()
            .map(FileKind::from_str)
            .unwrap_or_default();

        let (id, url) = self
            .files
            .create_ticket(
                req.instance_id,
                req.user_id,
                req.size,
                &req.content_type,
                kind,
            )
            .await?;

        info!(
            "Created upload ticket for user {}, id={id}, size={}; addr={} agent={}",
            req.user_id, req.size, req.remote_addr, req.user_agent
        );

        Ok(FileUploadResponse {
            id: id.to_string(),
            url: Some(url),
        })
    }

    pub async fn finish_upload(&self, instance_id: u64, user_id: u64, id: u64) -> Result<()> {
        self.files.finish(instance_id, user_id, id).await?;
        info!("Upload {id} finished by user {user_id}");
        Ok(())
    }
}

impl Injectable for UploadService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            files: Arc::new(ctx.build::<FileService>()?),
        })
    }
}
