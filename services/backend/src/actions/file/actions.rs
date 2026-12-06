use actix_web::{delete, get, web::Json, web::Path, HttpResponse};
use serde::Deserialize;

use super::schemas::FileStatusResponse;
use crate::domain::file::FileService;
use crate::services::app::{
    CurrentInstance, PhotoManage, PhotoRead, RequireAccess, RequirePermission,
};
use crate::services::Injected;
use crate::types::Result;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[get("/{id:\\d+}/status")]
pub async fn get_file_status_action(
    _access: RequireAccess<PhotoRead>,
    instance: CurrentInstance,
    file_service: Injected<FileService>,
    path: Path<PathInfo>,
) -> Result<Json<FileStatusResponse>> {
    let file = file_service.get_in_instance(instance.id, path.id).await?;

    Ok(Json(file.into()))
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
