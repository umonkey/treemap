use crate::domain::instance::{InstanceRead, InstanceService, InstanceUpdate};
use crate::services::app::{CurrentInstance, InstanceManage, RequirePermission};
use crate::services::Injected;
use crate::types::Result;
use actix_web::web::Json;
use actix_web::{get, patch, HttpResponse};

#[get("")]
pub async fn get_instance_action(
    _user: RequirePermission<InstanceManage>,
    instance: CurrentInstance,
) -> Result<Json<InstanceRead>> {
    Ok(Json(instance.0.into()))
}

#[patch("")]
pub async fn update_instance_action(
    user: RequirePermission<InstanceManage>,
    instance: CurrentInstance,
    service: Injected<InstanceService>,
    payload: Json<InstanceUpdate>,
) -> Result<HttpResponse> {
    service
        .update(*user, &instance.domain, payload.into_inner())
        .await?;

    Ok(HttpResponse::NoContent().finish())
}
