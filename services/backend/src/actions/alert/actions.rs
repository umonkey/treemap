use super::schemas::{AddAlertPayload, AlertPhotosResponse, AlertRead, UpdateAlertPayload};
use crate::domain::alert::{AlertRepository, AlertService};
use crate::domain::alert_file::AlertFileService;
use crate::domain::iam::IamService;
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::alert_loader::{AlertFull, AlertList, AlertLoader};
use crate::services::app::{
    AlertCreate, AlertManage, CurrentInstance, OptionalUserId, PhotoRead, RequireAccess,
    RequirePermission, TreeRead, UserId,
};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::web::{Json, Path};
use actix_web::{get, patch, post, HttpResponse};
use serde::Deserialize;

/// Maximum number of alerts returned by the admin review list.
const RECENT_ALERTS_LIMIT: u64 = 100;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[post("")]
pub async fn add_alert_action(
    instance: CurrentInstance,
    user_id: RequirePermission<AlertCreate>,
    payload: Json<AddAlertPayload>,
    service: Injected<AlertFileService>,
) -> Result<Json<AlertRead>> {
    let alert = service
        .create_alert(
            instance.id,
            *user_id,
            payload.lat,
            payload.lon,
            payload.description.clone(),
            payload.files.clone(),
        )
        .await?;

    // The permission extractor already proved the creator holds `alert:create`.
    Ok(Json(AlertRead::from_domain(&alert, true)))
}

#[get("")]
pub async fn list_alerts_action(
    instance: CurrentInstance,
    _user: RequirePermission<AlertManage>,
    alerts: Injected<AlertRepository>,
    loader: Injected<AlertLoader>,
) -> Result<Json<AlertList>> {
    let recent = alerts.get_recent(instance.id, RECENT_ALERTS_LIMIT).await?;

    Ok(Json(loader.load(&recent).await?))
}

#[get("/{id:\\d+}/full")]
pub async fn get_alert_full_action(
    instance: CurrentInstance,
    _user: RequirePermission<AlertManage>,
    path: Path<PathInfo>,
    alerts: Injected<AlertRepository>,
    loader: Injected<AlertLoader>,
) -> Result<Json<AlertFull>> {
    let alert = alerts.get(path.id).await?.ok_or(Error::AlertNotFound)?;

    if alert.instance_id != instance.id {
        return Err(Error::AlertNotFound);
    }

    Ok(Json(loader.load_one(&alert).await?))
}

#[get("/active.geojson")]
pub async fn get_active_alerts_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    alerts: Injected<AlertRepository>,
) -> Result<HttpResponse> {
    let active_alerts = alerts.get_active(instance.id, 7).await?;
    Ok(crate::responders::geo_json::respond_with_alerts(
        &active_alerts,
        7,
    ))
}

#[get("/{id:\\d+}")]
pub async fn get_alert_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    user_id: OptionalUserId,
    path: Path<PathInfo>,
    alerts: Injected<AlertRepository>,
    iam: Injected<IamService>,
) -> Result<Json<AlertRead>> {
    let alert = alerts.get(path.id).await?.ok_or(Error::AlertNotFound)?;

    if alert.instance_id != instance.id {
        return Err(Error::AlertNotFound);
    }

    let editable = if *user_id == 0 {
        false
    } else {
        let rights = iam.get_user_rights(*user_id).await?;
        alert.is_editable(*user_id, &rights)
    };

    Ok(Json(AlertRead::from_domain(&alert, editable)))
}

#[patch("/{id:\\d+}")]
pub async fn update_alert_action(
    instance: CurrentInstance,
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateAlertPayload>,
    service: Injected<AlertService>,
) -> Result<Json<AlertRead>> {
    let alert = service
        .update_description(instance.id, path.id, *user_id, &payload.description)
        .await?;

    Ok(Json(AlertRead::from_domain(&alert, true)))
}

#[get("/{id:\\d+}/photos")]
pub async fn get_alert_photos_action(
    _access: RequireAccess<PhotoRead>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    photos: Injected<AlertFileService>,
) -> Result<Json<AlertPhotosResponse>> {
    let base_url = get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/");
    let photos = photos.get_urls(instance.id, path.id, &base_url).await?;

    Ok(Json(AlertPhotosResponse { photos }))
}
