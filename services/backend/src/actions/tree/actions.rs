use super::schemas::AddTreePayload;
use super::schemas::*;
use crate::actions::pagination::{
    parse_pair_cursor, parse_u64_cursor, take_page_with_has_more, PaginationQuery,
};
use crate::actions::tree::schemas::ObservationRead;
use crate::actions::user::UserList;
use crate::domain::file::parse_file_ids;
use crate::domain::journal::JournalService;
use crate::domain::like::LikeService;
use crate::domain::observation::ObservationService;
use crate::domain::panorama::PanoramaService;
use crate::domain::tree::NewTreeDefaultsResponse;
use crate::domain::tree::ReplaceTreeRequest;
use crate::domain::tree::{
    AddTreeRequest, GetTreesRequest, TreeService, TreeStats, UpdateTreeRequest,
};
use crate::domain::tree_file::TreeFileService;
use crate::domain::user::UserService;
use crate::services::app::{
    OptionalUserId, PhotoCreate, PhotoManage, RequirePermission, TreeCreate, UserId,
};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::tree_loader::SingleTreeResponse;
use crate::services::tree_loader::{TreeList, TreeLoader};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, put, HttpResponse};
use log::warn;
use serde::Deserialize;

const DEFAULT_PAGE_SIZE: u64 = 50;
const MAX_PAGE_SIZE: u64 = 50;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePhotos {
    pub files: Vec<String>,
}

#[post("/{id:\\d+}/photos")]
pub async fn add_photos_action(
    user_id: RequirePermission<PhotoCreate>,
    path: Path<PathInfo>,
    payload: Json<UpdatePhotos>,
    service: Injected<TreeFileService>,
) -> Result<HttpResponse> {
    let file_ids = parse_file_ids(&payload.files)?;

    service.attach(path.id, *user_id, file_ids).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[post("")]
pub async fn add_trees_action(
    user_id: UserId,
    payload: Json<AddTreePayload>,
    trees_service: Injected<TreeService>,
    panorama_service: Injected<PanoramaService>,
) -> Result<HttpResponse> {
    add_trees(
        *user_id,
        payload.into_inner(),
        &trees_service,
        &panorama_service,
    )
    .await
}

async fn add_trees(
    user_id: u64,
    payload: AddTreePayload,
    trees_service: &TreeService,
    panorama_service: &PanoramaService,
) -> Result<HttpResponse> {
    let trees = trees_service
        .add_trees(AddTreeRequest {
            points: payload.points.clone(),
            species: payload.species.clone(),
            notes: payload.notes.clone(),
            height: payload.height,
            circumference: payload.circumference,
            diameter: payload.diameter,
            state: payload.state,
            user_id,
            year: payload.year,
            files: payload.files.clone(),
            address: payload.address.clone(),
        })
        .await?;

    if let Err(error) = panorama_service.delete_recent_hints_by(user_id).await {
        warn!("Failed to clear recent panorama hints for user {user_id}: {error}");
    }

    let response = TreeList::from_trees(&trees);

    Ok(HttpResponse::Created().json(response))
}

#[get("/new")]
pub async fn get_new_trees_action(
    query: Query<PaginationQuery>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut trees = service.get_new_trees(cursor, limit + 1).await?;
    let has_more = take_page_with_has_more(&mut trees, limit);
    let next_cursor = if has_more {
        trees
            .last()
            .map(|tree| format!("{}:{}", tree.added_at, tree.id))
    } else {
        None
    };

    let list = loader
        .load_list(&trees)
        .await?
        .with_next_cursor(next_cursor);

    Ok(Json(list))
}

#[get("/liked")]
pub async fn get_liked_trees_action(
    user_id: UserId,
    query: Query<PaginationQuery>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut items = service.get_liked_trees(*user_id, cursor, limit + 1).await?;
    let has_more = take_page_with_has_more(&mut items, limit);
    let next_cursor = if has_more {
        items
            .last()
            .map(|(tree, liked_at)| format!("{liked_at}:{}", tree.id))
    } else {
        None
    };
    let trees: Vec<_> = items.into_iter().map(|(tree, _)| tree).collect();

    let res = loader
        .load_list(&trees)
        .await?
        .with_next_cursor(next_cursor);

    Ok(Json(res))
}

#[get("/{id:\\d+}")]
pub async fn get_tree_action(
    path: Path<PathInfo>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service.get_tree(path.id).await?;
    let res = loader.load_single(&tree).await?;
    Ok(Json(res))
}

#[get("/defaults")]
pub async fn get_tree_defaults_action(
    user_id: UserId,
    service: Injected<TreeService>,
) -> Result<Json<NewTreeDefaultsResponse>> {
    let response = service.get_defaults(*user_id).await?;
    Ok(Json(response))
}

#[get("/{id:\\d+}/history")]
pub async fn get_tree_history_action(
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let offset = parse_u64_cursor(query.cursor.as_deref())?.unwrap_or(0);
    let limit = query.limit.map(|l| l.max(1));
    let mut changes = service
        .tree_history(path.id, limit.map(|l| l + 1), Some(offset))
        .await?;

    let next_cursor = match limit {
        Some(l) if take_page_with_has_more(&mut changes, l) => Some((offset + l).to_string()),
        _ => None,
    };

    let res = loader
        .load_list(&changes)
        .await?
        .with_next_cursor(next_cursor);

    Ok(Json(res))
}

#[get("/{id:\\d+}/observations")]
pub async fn get_tree_observations_action(
    path: Path<PathInfo>,
    service: Injected<ObservationService>,
) -> Result<Json<ObservationRead>> {
    let observation = service.get(path.id).await?;
    Ok(Json(ObservationRead::from_domain(&observation)))
}

#[post("/{id:\\d+}/observations")]
pub async fn add_tree_observation_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<AddObservationRequest>,
    service: Injected<ObservationService>,
) -> Result<Json<ObservationRead>> {
    let observation = service.add(path.id, *user_id, payload.to_flags()).await?;

    Ok(Json(ObservationRead::from_domain(&observation)))
}

#[get("/stats")]
pub async fn get_tree_stats_action(service: Injected<TreeService>) -> Result<Json<TreeStats>> {
    let stats = service.get_stats().await?;
    Ok(Json(stats))
}

#[get("")]
pub async fn get_trees_action(
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let trees = service.get_trees(&query, *user_id).await?;

    Ok(Json(loader.load_list(&trees).await?))
}

#[get("/trees.geojson")]
pub async fn get_trees_json_action(
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    let trees = service.get_trees(&query, *user_id).await?;

    Ok(crate::responders::geo_json::respond_with_trees(
        &trees, query.zoom,
    ))
}

#[get("/search.csv")]
pub async fn search_trees_csv_action(
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    let trees = service.get_trees(&query, *user_id).await?;

    crate::responders::csv::trees_to_csv(trees, "trees")
}

#[get("/search.geojson")]
pub async fn search_trees_json_action(
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    let trees = service.get_trees(&query, *user_id).await?;

    Ok(crate::responders::geo_json::respond_with_trees_download(
        &trees,
    ))
}

#[get("/updated")]
pub async fn get_updated_trees_action(
    query: Query<PaginationQuery>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut trees = service.get_recently_updated(cursor, limit + 1).await?;
    let has_more = take_page_with_has_more(&mut trees, limit);
    let next_cursor = if has_more {
        trees
            .last()
            .map(|tree| format!("{}:{}", tree.updated_at, tree.id))
    } else {
        None
    };

    let res = loader
        .load_list(&trees)
        .await?
        .with_next_cursor(next_cursor);

    Ok(Json(res))
}

#[post("/{id:\\d+}/likes")]
pub async fn like_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    service: Injected<LikeService>,
) -> Result<HttpResponse> {
    service.like_tree(path.id, *user_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[put("/{id:\\d+}/position")]
pub async fn move_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<MoveRequestPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .move_tree(path.id, *user_id, payload.lat, payload.lon)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/replace")]
pub async fn replace_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<ReplaceTreeRequestPayload>,
    service: Injected<TreeService>,
) -> Result<Json<TreeList>> {
    let trees = service
        .replace_tree(ReplaceTreeRequest {
            id: path.id,
            user_id: *user_id,
            species: payload.species.clone(),
            notes: payload.notes.clone(),
            height: payload.height,
            circumference: payload.circumference,
            diameter: payload.diameter,
            state: payload.state,
            year: payload.year,
            files: payload.files.clone(),
        })
        .await?;

    Ok(Json(TreeList::from_trees(&trees)))
}

#[delete("/{id:\\d+}/likes")]
pub async fn unlike_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    service: Injected<LikeService>,
) -> Result<HttpResponse> {
    service.unlike_tree(path.id, *user_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[put("/{id:\\d+}")]
pub async fn update_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateTreeRequestPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_tree(UpdateTreeRequest {
            id: path.id,
            lat: payload.lat,
            lon: payload.lon,
            species: payload.species.clone(),
            notes: payload.notes.clone(),
            height: payload.height,
            circumference: payload.circumference,
            diameter: payload.diameter,
            state: payload.state,
            user_id: *user_id,
            year: payload.year,
            address: payload.address.clone(),
        })
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[patch("/{id:\\d+}")]
pub async fn update_tree_partial_action(
    user_id: RequirePermission<TreeCreate>,
    path: Path<PathInfo>,
    payload: Json<UpdateTreePartialPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let species = payload.species.clone().ok_or(Error::BadRequest)?;

    let tree = service.update_species(path.id, species, *user_id).await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/circumference")]
pub async fn update_tree_circumference_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateCircumferencePayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_circumference(path.id, payload.value, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/diameter")]
pub async fn update_tree_diameter_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateDiameterPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_diameter(path.id, payload.value, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/height")]
pub async fn update_tree_height_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateHeightPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_height(path.id, payload.value, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/location")]
pub async fn update_tree_location_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateLocationPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_location(path.id, payload.lat, payload.lon, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/state")]
pub async fn update_tree_state_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateStatePayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_state(path.id, payload.value, *user_id, payload.comment.clone())
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/thumbnail")]
pub async fn update_tree_thumbnail_action(
    user_id: RequirePermission<PhotoManage>,
    path: Path<PathInfo>,
    payload: Json<ThumbnailPayload>,
    service: Injected<TreeFileService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let file_id = payload.file.parse().map_err(|_| Error::BadImage)?;

    let tree = service.set_thumbnail(path.id, file_id, *user_id).await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[get("/{id:\\d+}/actors")]
pub async fn get_tree_actors_action(
    path: Path<PathInfo>,
    service: Injected<UserService>,
) -> Result<Json<UserList>> {
    let users = service.get_tree_actors(path.id).await?;
    Ok(Json(UserList::from(users)))
}
