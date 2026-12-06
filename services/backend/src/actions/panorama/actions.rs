use super::schemas::{
    AddPanoramaHintRequest, CompleteMultipartRequest, GetPanoramaHintsRequest,
    GetPanoramasGeoJSONRequest, MultipartUploadResponse, PanoramaExport, PanoramaFileList,
    PanoramaHintList, PanoramaImageExport, PanoramaImageRead, PanoramaList, PanoramaMetaExport,
    PanoramaRead, PanoramaTrackResponse, RestartPanoramaRequest, StartMultipartRequest, TrackPoint,
    UpdatePanoramaImageRequest, UploadUrlResponse,
};
use crate::domain::panorama::{CreatePanorama, PanoramaHint, PanoramaService, UpdatePanorama};
use crate::domain::tree::Bounds;
use crate::services::app::{CurrentInstance, PanoEdit, RequireAccess, RequirePermission, TreeRead};
use crate::services::Injected;
use crate::types::*;
use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, HttpResponse};

#[get("")]
pub async fn list_panoramas_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
) -> Result<Json<PanoramaList>> {
    let panoramas = service.get_panoramas_for_instance(instance.id).await?;
    let panoramas = panoramas.into_iter().map(PanoramaRead::from).collect();
    Ok(Json(PanoramaList { panoramas }))
}

#[post("")]
pub async fn create_panorama_action(
    instance: CurrentInstance,
    user_id: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    body: Json<CreatePanorama>,
) -> Result<HttpResponse> {
    let panorama = service
        .create_panorama(instance.id, body.into_inner(), *user_id)
        .await?;
    Ok(HttpResponse::Created().json(PanoramaRead::from(panorama)))
}

#[get("/{id}")]
pub async fn get_panorama_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaRead>> {
    let id = path.into_inner();
    let panorama = service.get_panorama_in_instance(instance.id, id).await?;
    let hints_count = service.count_hints_by_panorama(id).await?;
    let mut res = PanoramaRead::from(panorama);
    res.hints_count = Some(hints_count as usize);
    Ok(Json(res))
}

#[get("/{id}/files")]
pub async fn list_panorama_files_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaFileList>> {
    let id = path.into_inner();
    let files = service.get_panorama_files(instance.id, id).await?;
    Ok(Json(PanoramaFileList { files }))
}

#[get("/{id}.geojson")]
pub async fn get_panorama_geo_json_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    let panorama = service.get_panorama_in_instance(instance.id, id).await?;
    let images = service.get_panorama_images(id).await?;

    let images_with_offsets: Vec<_> = images
        .into_iter()
        .map(|img| {
            (
                img,
                panorama.created_at,
                panorama.lat_offset,
                panorama.lon_offset,
            )
        })
        .collect();

    Ok(crate::responders::geo_json::respond_with_panorama(
        &images_with_offsets,
    ))
}

#[get("/{id}/export")]
pub async fn export_panorama_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaExport>> {
    let id = path.into_inner();
    let (panorama, images) = service.export_panorama(instance.id, id).await?;
    let meta = PanoramaMetaExport::from(panorama.clone());
    let images = images
        .into_iter()
        .map(|img| PanoramaImageExport {
            filename: img.filename,
            lat: img.lat + panorama.lat_offset,
            lon: img.lng + panorama.lon_offset,
            heading: img.heading,
            pitch: img.pitch,
            roll: img.roll,
        })
        .collect();

    Ok(Json(PanoramaExport { meta, images }))
}

#[get("/images/{id}")]
pub async fn get_panorama_image_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaImageRead>> {
    let id = path.into_inner();
    let res = service.get_image_metadata(instance.id, id).await?;
    Ok(Json(res))
}

#[patch("/images/{id}")]
pub async fn update_panorama_image_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
    body: Json<UpdatePanoramaImageRequest>,
) -> Result<Json<PanoramaImageRead>> {
    let id = path.into_inner();
    let res = service
        .update_image_hidden(instance.id, id, body.into_inner().hidden)
        .await?;
    Ok(Json(res))
}

#[patch("/{id}")]
pub async fn update_panorama_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
    body: Json<UpdatePanorama>,
) -> Result<Json<PanoramaRead>> {
    let id = path.into_inner();
    let panorama = service
        .update_panorama(instance.id, id, body.into_inner())
        .await?;
    let hints_count = service.count_hints_by_panorama(id).await?;
    let mut res = PanoramaRead::from(panorama);
    res.hints_count = Some(hints_count as usize);
    Ok(Json(res))
}

#[post("/{id}/restart")]
pub async fn restart_panorama_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
    body: Json<RestartPanoramaRequest>,
) -> Result<Json<PanoramaRead>> {
    let id = path.into_inner();
    let body = body.into_inner();

    let panorama = service
        .restart_panorama(instance.id, id, body.delete_temporary_files)
        .await?;

    Ok(Json(panorama.into()))
}

#[post("/{id}/video")]
pub async fn verify_video_upload_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaRead>> {
    let id = path.into_inner();
    let panorama = service.verify_video_upload(instance.id, id).await?;
    Ok(Json(panorama.into()))
}

#[post("/{id}/video/multipart")]
pub async fn start_video_multipart_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
    body: Json<StartMultipartRequest>,
) -> Result<Json<MultipartUploadResponse>> {
    let id = path.into_inner();
    let (upload_id, urls) = service
        .start_video_multipart(instance.id, id, body.parts_count)
        .await?;
    Ok(Json(MultipartUploadResponse { upload_id, urls }))
}

#[post("/{id}/video/multipart/complete")]
pub async fn complete_video_multipart_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
    body: Json<CompleteMultipartRequest>,
) -> Result<Json<PanoramaRead>> {
    let id = path.into_inner();
    let body = body.into_inner();
    let panorama = service
        .complete_video_multipart(instance.id, id, &body.upload_id, body.parts)
        .await?;
    Ok(Json(panorama.into()))
}

#[get("/{id}/track")]
pub async fn get_track_upload_url_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<UploadUrlResponse>> {
    let id = path.into_inner();
    let url = service.get_track_upload_url(instance.id, id).await?;
    Ok(Json(UploadUrlResponse { url }))
}

#[post("/{id}/track")]
pub async fn verify_track_upload_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaRead>> {
    let id = path.into_inner();
    let panorama = service.verify_track_upload(instance.id, id).await?;
    Ok(Json(panorama.into()))
}

#[get("/{id}/track.json")]
pub async fn get_panorama_track_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaTrackResponse>> {
    let id = path.into_inner();
    let data = service.get_track_data(instance.id, id).await?;
    let points = crate::utils::parse_gpx(&data)?;

    let parse_timestamp = |time_str: &str| -> Option<f64> {
        chrono::DateTime::parse_from_rfc3339(time_str)
            .ok()
            .map(|dt| dt.timestamp() as f64 + dt.timestamp_subsec_nanos() as f64 / 1_000_000_000.0)
    };

    let first_timestamp = points
        .iter()
        .find_map(|p| p.time.as_deref().and_then(parse_timestamp))
        .unwrap_or(0.0);

    let mut track_points = Vec::new();

    for p in points {
        let timestamp = p.time.unwrap_or_default();
        let point_timestamp = if timestamp.is_empty() {
            0.0
        } else {
            parse_timestamp(&timestamp).unwrap_or(0.0)
        };
        let offset = point_timestamp - first_timestamp;
        track_points.push(TrackPoint {
            lat: p.lat,
            lng: p.lon,
            offset,
            timestamp,
        });
    }

    Ok(Json(PanoramaTrackResponse {
        track: track_points,
    }))
}

#[get("/panoramas.geojson")]
pub async fn get_panoramas_geo_json_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    query: Query<GetPanoramasGeoJSONRequest>,
) -> Result<HttpResponse> {
    let bounds = Bounds {
        n: query.n,
        e: query.e,
        s: query.s,
        w: query.w,
    };

    let mut images = Vec::new();
    if query.points {
        images = service
            .get_images_by_bounds(instance.id, bounds.clone())
            .await?;
    }

    let mut panoramas = Vec::new();
    if query.lines {
        panoramas = service.get_panoramas_by_bounds(instance.id, bounds).await?;
    }

    Ok(crate::responders::geo_json::respond_with_panoramas(
        &images, &panoramas,
    ))
}

#[get("/hints.geojson")]
pub async fn get_panorama_hints_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    query: Query<GetPanoramaHintsRequest>,
) -> Result<HttpResponse> {
    let bounds = Bounds {
        n: query.n,
        e: query.e,
        s: query.s,
        w: query.w,
    };

    let geojson = service.get_tree_hints_geojson(instance.id, bounds).await?;

    Ok(HttpResponse::Ok()
        .content_type("application/geo+json")
        .json(geojson))
}

#[get("/{id}/hints.geojson")]
pub async fn get_panorama_hints_by_id_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    let geojson = service.get_panorama_hints_geojson(instance.id, id).await?;

    Ok(HttpResponse::Ok()
        .content_type("application/geo+json")
        .json(geojson))
}

#[get("/images/{id}/hints")]
pub async fn get_panorama_image_hints_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<Json<PanoramaHintList>> {
    let id = path.into_inner();
    let hints = service.get_image_hints(instance.id, id).await?;
    Ok(Json(PanoramaHintList { hints }))
}

#[post("/images/{id}/hints")]
pub async fn add_panorama_image_hint_action(
    instance: CurrentInstance,
    user_id: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
    body: Json<AddPanoramaHintRequest>,
) -> Result<HttpResponse> {
    let image_id = path.into_inner();
    let hint = PanoramaHint {
        image_id,
        angle: body.angle,
        user_id: *user_id,
    };
    service.add_image_hint(instance.id, hint).await?;
    Ok(HttpResponse::NoContent().finish())
}

#[delete("/images/{id}/hints")]
pub async fn delete_panorama_image_hints_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<HttpResponse> {
    let image_id = path.into_inner();
    service.delete_image_hints(instance.id, image_id).await?;
    Ok(HttpResponse::NoContent().finish())
}

#[delete("/{id}/hints")]
pub async fn delete_panorama_hints_action(
    instance: CurrentInstance,
    _user: RequirePermission<PanoEdit>,
    service: Injected<PanoramaService>,
    path: Path<u64>,
) -> Result<HttpResponse> {
    let id = path.into_inner();
    service.delete_panorama_hints(instance.id, id).await?;
    Ok(HttpResponse::NoContent().finish())
}
