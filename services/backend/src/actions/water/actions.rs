use super::schemas::*;
use crate::domain::file::parse_file_ids;
use crate::domain::journal::JournalService;
use crate::domain::water::{AddWaterRequest, GetWaterRequest, UpdateWaterRequest, WaterService};
use crate::domain::water_file::WaterFileService;
use crate::services::app::{
    CurrentInstance, RequireAccess, RequirePermission, TreeRead, WaterManage,
};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::water_loader::{WaterDetailsRead, WaterLoader};
use crate::services::Injected;
use crate::types::Result;
use actix_web::web::{Json, Path, Query};
use actix_web::{get, patch, post, HttpResponse};

#[post("")]
pub async fn add_water_action(
    instance: CurrentInstance,
    user_id: RequirePermission<WaterManage>,
    payload: Json<AddWaterPayload>,
    service: Injected<WaterService>,
    files: Injected<WaterFileService>,
) -> Result<Json<WaterSourceRead>> {
    let source = service
        .add_source(AddWaterRequest {
            instance_id: instance.id,
            lat: payload.lat,
            lon: payload.lon,
            user_id: *user_id,
        })
        .await?;

    let file_ids = parse_file_ids(&payload.files)?;
    files
        .attach(instance.id, source.id, *user_id, file_ids)
        .await?;

    Ok(Json(WaterSourceRead::from_source(&source)))
}

#[patch("/{id:\\d+}")]
pub async fn update_water_action(
    instance: CurrentInstance,
    user_id: RequirePermission<WaterManage>,
    path: Path<PathInfo>,
    payload: Json<UpdateWaterPayload>,
    service: Injected<WaterService>,
    files: Injected<WaterFileService>,
) -> Result<Json<WaterSourceRead>> {
    let source = service
        .update_source(UpdateWaterRequest {
            id: path.id,
            instance_id: instance.id,
            lat: payload.lat,
            lon: payload.lon,
            status: payload.status.clone(),
            user_id: *user_id,
        })
        .await?;

    let file_ids = parse_file_ids(&payload.files)?;
    files
        .attach(instance.id, source.id, *user_id, file_ids)
        .await?;

    Ok(Json(WaterSourceRead::from_source(&source)))
}

#[post("/{id:\\d+}/photos")]
pub async fn add_water_photos_action(
    user_id: RequirePermission<WaterManage>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateWaterPhotosPayload>,
    service: Injected<WaterFileService>,
) -> Result<HttpResponse> {
    let file_ids = parse_file_ids(&payload.files)?;

    service
        .attach(instance.id, path.id, *user_id, file_ids)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

#[get("/{id:\\d+}/history")]
pub async fn get_water_history_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    query: Query<WaterHistoryQuery>,
    water_service: Injected<WaterService>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let source = water_service.get_source(instance.id, path.id).await?;
    let limit = query.limit.map(|limit| limit.max(1));

    let changes = service.water_history(source.id, limit, None).await?;

    let res = loader.load_list(&changes).await?;

    Ok(Json(res))
}

#[get("/water.geojson")]
pub async fn get_water_json_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    query: Query<GetWaterRequest>,
    service: Injected<WaterService>,
) -> Result<HttpResponse> {
    let sources = service.get_sources(instance.id, &query).await?;

    Ok(crate::responders::geo_json::respond_with_water(&sources))
}

#[get("/{id:\\d+}")]
pub async fn get_water_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    service: Injected<WaterService>,
    loader: Injected<WaterLoader>,
) -> Result<Json<WaterDetailsRead>> {
    let source = service.get_source(instance.id, path.id).await?;

    let res = loader.load(instance.id, &source).await?;

    Ok(Json(res))
}
