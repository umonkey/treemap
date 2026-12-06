//! Handle file upload tickets and finalization.

use super::schemas::*;
use crate::actions::tree::FileUploadResponse;
use crate::domain::upload::{CreateUploadTicketRequest, UploadService};
use crate::services::app::{CurrentInstance, UserId};
use crate::services::Injected;
use crate::types::*;
use crate::utils::*;
use actix_web::web::{Json, Path};
use actix_web::{post, HttpRequest, HttpResponse};

#[post("")]
pub async fn upload_action(
    upload_service: Injected<UploadService>,
    instance: CurrentInstance,
    user_id: UserId,
    req: HttpRequest,
    payload: Json<UploadTicketRequest>,
) -> Result<Json<FileUploadResponse>> {
    let remote_addr = get_remote_addr(&req).ok_or(Error::RemoteAddrNotSet)?;
    let user_agent = get_user_agent(&req).ok_or(Error::UserAgentNotSet)?;

    let rec = upload_service
        .create_upload_ticket(CreateUploadTicketRequest {
            instance_id: instance.id,
            user_id: *user_id,
            size: payload.size,
            content_type: payload.content_type.clone(),
            kind: payload.kind.clone(),
            remote_addr,
            user_agent,
        })
        .await?;

    Ok(Json(rec))
}

#[post("/{id}/finish")]
pub async fn finish_upload_action(
    upload_service: Injected<UploadService>,
    instance: CurrentInstance,
    user_id: UserId,
    path: Path<u64>,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    upload_service
        .finish_upload(instance.id, *user_id, id)
        .await?;
    Ok(HttpResponse::NoContent().finish())
}
