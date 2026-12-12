use actix_web::{delete, web::Path, HttpResponse};
use serde::Deserialize;

use crate::domain::file::FileService;
use crate::services::app::{CurrentInstance, PhotoManage, RequirePermission};
use crate::services::Injected;
use crate::types::Result;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[delete("/{id:\\d+}")]
pub async fn delete_file_action(
    instance: CurrentInstance,
    user_id: RequirePermission<PhotoManage>,
    file_service: Injected<FileService>,
    path: Path<PathInfo>,
) -> Result<HttpResponse> {
    file_service.delete(instance.id, *user_id, path.id).await?;

    Ok(HttpResponse::NoContent().finish())
}
