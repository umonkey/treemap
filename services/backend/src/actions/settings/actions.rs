use crate::domain::settings::{
    AppSettingsService, Settings, SettingsService, UpdateSettingsRequest,
};
use crate::services::app::{CurrentInstance, OptionalUserId, UserId};
use crate::services::Injected;
use crate::types::Result;
use actix_web::web::Json;
use actix_web::{get, patch, HttpResponse};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RequestPayload {
    pub name: Option<String>,
    pub picture: Option<String>,
}

#[patch("")]
pub async fn update_settings_action(
    user_id: UserId,
    settings_service: Injected<SettingsService>,
    payload: Json<RequestPayload>,
) -> Result<HttpResponse> {
    settings_service
        .update(UpdateSettingsRequest {
            user_id: *user_id,
            name: payload.name.clone(),
            picture: payload.picture.clone(),
        })
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

#[get("")]
pub async fn get_settings_action(
    instance: CurrentInstance,
    user_id: OptionalUserId,
    settings_service: Injected<AppSettingsService>,
) -> Result<Json<Settings>> {
    Ok(Json(
        settings_service
            .get(&instance.domain, *user_id != 0)
            .await?,
    ))
}
