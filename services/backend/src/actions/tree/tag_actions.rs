use super::schemas::{SetTagPayload, TreeTagList, TreeTagRead};
use super::PathInfo;
use crate::domain::tag::TreeTagService;
use crate::services::app::{RequirePermission, TreeTag};
use crate::services::Injected;
use crate::types::Result;
use actix_web::web::{Json, Path};
use actix_web::{delete, get, put, HttpResponse};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TagPath {
    pub id: u64,
    pub name: String,
}

#[get("/{id:\\d+}/tags")]
pub async fn get_tree_tags_action(
    path: Path<PathInfo>,
    service: Injected<TreeTagService>,
) -> Result<Json<TreeTagList>> {
    let tags = service.list(path.id).await?;

    Ok(Json(TreeTagList::from_tags(&tags)))
}

#[put("/{id:\\d+}/tags/{name}")]
pub async fn set_tree_tag_action(
    _user: RequirePermission<TreeTag>,
    path: Path<TagPath>,
    payload: Json<SetTagPayload>,
    service: Injected<TreeTagService>,
) -> Result<Json<TreeTagRead>> {
    let tag = service
        .set(path.id, &path.name, &payload.value, *_user)
        .await?;

    Ok(Json(TreeTagRead::from(&tag)))
}

#[delete("/{id:\\d+}/tags/{name}")]
pub async fn delete_tree_tag_action(
    _user: RequirePermission<TreeTag>,
    path: Path<TagPath>,
    service: Injected<TreeTagService>,
) -> Result<HttpResponse> {
    service.remove(path.id, &path.name).await?;

    Ok(HttpResponse::NoContent().finish())
}
