use super::schemas::AddTreePayload;
use super::schemas::*;
use crate::actions::tree::schemas::ObservationRead;
use crate::actions::user::UserList;
use crate::domain::file::parse_file_ids;
use crate::domain::idempotency::{IdempotencyRecord, IdempotencyRepository};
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
use crate::utils::get_timestamp;
use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, patch, post, put, HttpRequest, HttpResponse};
use log::warn;
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[derive(Debug, Deserialize)]
pub struct HistoryRequest {
    pub limit: Option<u64>,
    pub offset: Option<u64>,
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

    Ok(HttpResponse::Accepted().finish())
}

#[post("")]
pub async fn add_trees_action(
    req: HttpRequest,
    user_id: UserId,
    payload: Json<AddTreePayload>,
    trees_service: Injected<TreeService>,
    panorama_service: Injected<PanoramaService>,
    idempotency: Injected<IdempotencyRepository>,
) -> Result<HttpResponse> {
    add_trees(
        &req,
        *user_id,
        payload.into_inner(),
        &trees_service,
        &panorama_service,
        &idempotency,
    )
    .await
}

async fn add_trees(
    req: &HttpRequest,
    user_id: u64,
    payload: AddTreePayload,
    trees_service: &TreeService,
    panorama_service: &PanoramaService,
    idempotency: &IdempotencyRepository,
) -> Result<HttpResponse> {
    let key = read_idempotency_key(req)?;
    let request_hash = match &key {
        Some(_) => Some(hash_payload(&payload)?),
        None => None,
    };

    if let (Some(key), Some(request_hash)) = (&key, &request_hash) {
        if let Some(record) = idempotency.find(user_id, key).await? {
            if record.request_hash != *request_hash {
                return Err(Error::IdempotencyConflict);
            }

            return Ok(HttpResponse::Ok()
                .content_type("application/json")
                .body(record.response_body));
        }
    }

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

    let (Some(key), Some(request_hash)) = (key, request_hash) else {
        return Ok(HttpResponse::Ok().json(response));
    };

    let body = serde_json::to_string(&response)?;

    idempotency
        .insert(&IdempotencyRecord {
            user_id,
            key,
            request_hash,
            response_status: 200,
            response_body: body.clone(),
            created_at: get_timestamp(),
        })
        .await?;

    Ok(HttpResponse::Ok()
        .content_type("application/json")
        .body(body))
}

const IDEMPOTENCY_HEADER: &str = "Idempotency-Key";
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

fn read_idempotency_key(req: &HttpRequest) -> Result<Option<String>> {
    let Some(value) = req.headers().get(IDEMPOTENCY_HEADER) else {
        return Ok(None);
    };

    let key = value.to_str().map_err(|_| invalid_idempotency_key())?;

    if key.is_empty()
        || key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !key.bytes().all(|byte| byte.is_ascii_graphic())
    {
        return Err(invalid_idempotency_key());
    }

    Ok(Some(key.to_string()))
}

fn invalid_idempotency_key() -> Error {
    Error::BadRequestMessage(
        "Invalid Idempotency-Key: it must be 1 to 128 visible ASCII bytes.".to_string(),
    )
}

fn hash_payload(payload: &AddTreePayload) -> Result<String> {
    let bytes = serde_json::to_vec(payload)?;

    Ok(hex::encode(Sha256::digest(bytes)))
}

#[get("/new")]
pub async fn get_new_trees_action(
    query: Query<AddedTreesRequest>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let count = query.get_count();
    let skip = query.get_skip();
    let trees = service.get_new_trees(count, skip).await?;
    let trees = loader.load_list(&trees).await?;
    Ok(Json(trees))
}

#[get("/liked")]
pub async fn get_liked_trees_action(
    user_id: UserId,
    query: Query<AddedTreesRequest>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let count = query.get_count();
    let skip = query.get_skip();
    let trees = service.get_liked_trees(*user_id, count, skip).await?;
    let res = loader.load_list(&trees).await?;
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
    query: Query<HistoryRequest>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let changes = service
        .tree_history(path.id, query.limit, query.offset)
        .await?;
    let res = loader.load_list(&changes).await?;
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

#[get("/geo.json")]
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

#[get("/search.json")]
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
    query: Query<AddedTreesRequest>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let count = query.get_count();
    let skip = query.get_skip();
    let trees = service.get_recently_updated(count, skip).await?;
    let res = loader.load_list(&trees).await?;
    Ok(Json(res))
}

#[post("/{id:\\d+}/likes")]
pub async fn like_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    service: Injected<LikeService>,
) -> Result<HttpResponse> {
    service.like_tree(path.id, *user_id).await?;

    Ok(HttpResponse::Accepted()
        .content_type("application/json")
        .finish())
}

#[put("/{id:\\d+}/position")]
pub async fn move_tree_action(
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<MoveRequestPayload>,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    service
        .move_tree(path.id, *user_id, payload.lat, payload.lon)
        .await?;

    Ok(HttpResponse::Accepted()
        .content_type("application/json")
        .finish())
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

    Ok(HttpResponse::Accepted()
        .content_type("application/json")
        .finish())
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
) -> Result<HttpResponse> {
    let file_id = payload.file.parse().map_err(|_| Error::BadImage)?;

    service.set_thumbnail(path.id, file_id, *user_id).await?;

    Ok(HttpResponse::Accepted()
        .content_type("application/json")
        .finish())
}

#[get("/{id:\\d+}/actors")]
pub async fn get_tree_actors_action(
    path: Path<PathInfo>,
    service: Injected<UserService>,
) -> Result<Json<UserList>> {
    let users = service.get_tree_actors(path.id).await?;
    Ok(Json(UserList::from(users)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tree::{LatLon, TreeState};
    use crate::infra::database::CountQuery;
    use crate::services::{AppState, ContextExt};
    use actix_web::body::to_bytes;
    use actix_web::test::TestRequest;

    async fn setup() -> AppState {
        AppState::new().await.expect("Error creating app state.")
    }

    fn make_payload(species: &str) -> AddTreePayload {
        AddTreePayload {
            points: vec![LatLon {
                lat: 40.1,
                lon: 44.1,
            }],
            species: species.to_string(),
            notes: None,
            height: None,
            circumference: None,
            diameter: None,
            state: TreeState::Alive,
            year: None,
            address: None,
            files: vec![],
        }
    }

    fn make_request(key: &str) -> HttpRequest {
        TestRequest::default()
            .insert_header(("Idempotency-Key", key))
            .to_http_request()
    }

    async fn call(
        state: &AppState,
        request: HttpRequest,
        payload: AddTreePayload,
    ) -> Result<HttpResponse> {
        let trees = state
            .build::<TreeService>()
            .expect("Error creating TreeService");
        let panorama = state
            .build::<PanoramaService>()
            .expect("Error creating PanoramaService");
        let idempotency = state
            .build::<IdempotencyRepository>()
            .expect("Error creating IdempotencyRepository");

        add_trees(&request, 1, payload, &trees, &panorama, &idempotency).await
    }

    #[tokio::test]
    async fn test_add_trees_is_idempotent_on_replay() {
        let state = setup().await;

        let first = call(&state, make_request("create:1"), make_payload("Birch"))
            .await
            .expect("Error creating a tree.");

        let first_body = to_bytes(first.into_body())
            .await
            .expect("Error reading the first response body.");

        let second = call(&state, make_request("create:1"), make_payload("Birch"))
            .await
            .expect("Error replaying the request.");

        let second_body = to_bytes(second.into_body())
            .await
            .expect("Error reading the second response body.");

        assert_eq!(first_body, second_body);

        let count = state
            .database
            .count(CountQuery::new("trees"))
            .await
            .expect("Error counting trees.");

        assert_eq!(count, 1);
    }

    #[tokio::test]
    async fn test_add_trees_idempotency_rejects_a_different_payload() {
        let state = setup().await;

        call(&state, make_request("create:2"), make_payload("Birch"))
            .await
            .expect("Error creating a tree.");

        let error = call(&state, make_request("create:2"), make_payload("Oak"))
            .await
            .expect_err("Expected an idempotency conflict.");

        assert!(matches!(error, Error::IdempotencyConflict));

        let count = state
            .database
            .count(CountQuery::new("trees"))
            .await
            .expect("Error counting trees.");

        assert_eq!(count, 1);
    }

    #[tokio::test]
    async fn test_add_trees_idempotency_rejects_an_invalid_key() {
        let state = setup().await;

        let error = call(&state, make_request("has spaces"), make_payload("Birch"))
            .await
            .expect_err("Expected a bad request.");

        assert!(matches!(error, Error::BadRequestMessage(_)));
    }
}
