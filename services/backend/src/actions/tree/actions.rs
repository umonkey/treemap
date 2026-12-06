use super::schemas::AddTreePayload;
use super::schemas::*;
use crate::actions::pagination::{
    parse_pair_cursor, parse_u64_cursor, take_page_with_has_more, PaginationQuery,
};
use crate::actions::tree::schemas::ObservationRead;
use crate::domain::file::parse_file_ids;
use crate::domain::iam::IamService;
use crate::domain::journal::JournalService;
use crate::domain::observation::ObservationService;
use crate::domain::panorama::PanoramaService;
use crate::domain::tree::NewTreeDefaultsResponse;
use crate::domain::tree::ReplaceTreeRequest;
use crate::domain::tree::{
    AddTreeRequest, GetTreesRequest, TreeService, TreeStats, UpdateTreeRequest,
};
use crate::domain::tree_file::TreeFileService;
use crate::services::app::{
    CurrentInstance, OptionalUserId, Permission, PhotoCreate, PhotoManage, RequirePermission,
    TreeCreate, UserId,
};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::tree_loader::SingleTreeResponse;
use crate::services::tree_loader::{TreeList, TreeLoader};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::web::{Json, Path, Query};
use actix_web::{get, patch, post, put, HttpResponse};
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
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdatePhotos>,
    tree_service: Injected<TreeService>,
    service: Injected<TreeFileService>,
) -> Result<HttpResponse> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    let file_ids = parse_file_ids(&payload.files)?;

    service.attach(path.id, *user_id, file_ids).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[post("")]
pub async fn add_trees_action(
    user_id: UserId,
    instance: CurrentInstance,
    payload: Json<AddTreePayload>,
    trees_service: Injected<TreeService>,
    panorama_service: Injected<PanoramaService>,
) -> Result<HttpResponse> {
    add_trees(
        instance.id,
        *user_id,
        payload.into_inner(),
        &trees_service,
        &panorama_service,
    )
    .await
}

async fn add_trees(
    instance_id: u64,
    user_id: u64,
    payload: AddTreePayload,
    trees_service: &TreeService,
    panorama_service: &PanoramaService,
) -> Result<HttpResponse> {
    let trees = trees_service
        .add_trees(AddTreeRequest {
            instance_id,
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
    instance: CurrentInstance,
    query: Query<PaginationQuery>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut trees = service
        .get_new_trees(instance.id, cursor, limit + 1)
        .await?;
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
    instance: CurrentInstance,
    query: Query<PaginationQuery>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut items = service
        .get_liked_trees(instance.id, *user_id, cursor, limit + 1)
        .await?;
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
    instance: CurrentInstance,
    path: Path<PathInfo>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service.get_tree_for_instance(path.id, instance.id).await?;
    let res = loader.load_single(&tree).await?;
    Ok(Json(res))
}

#[get("/defaults")]
pub async fn get_tree_defaults_action(
    user_id: UserId,
    instance: CurrentInstance,
    service: Injected<TreeService>,
) -> Result<Json<NewTreeDefaultsResponse>> {
    let response = service.get_defaults(instance.id, *user_id).await?;
    Ok(Json(response))
}

#[get("/{id:\\d+}/history")]
pub async fn get_tree_history_action(
    instance: CurrentInstance,
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    tree_service: Injected<TreeService>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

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
    instance: CurrentInstance,
    path: Path<PathInfo>,
    tree_service: Injected<TreeService>,
    service: Injected<ObservationService>,
) -> Result<Json<ObservationRead>> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    let observation = service.get(path.id).await?;
    Ok(Json(ObservationRead::from_domain(&observation)))
}

#[post("/{id:\\d+}/observations")]
pub async fn add_tree_observation_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<AddObservationRequest>,
    tree_service: Injected<TreeService>,
    service: Injected<ObservationService>,
) -> Result<Json<ObservationRead>> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    let observation = service.add(path.id, *user_id, payload.to_flags()).await?;

    Ok(Json(ObservationRead::from_domain(&observation)))
}

#[get("/stats")]
pub async fn get_tree_stats_action(
    instance: CurrentInstance,
    service: Injected<TreeService>,
) -> Result<Json<TreeStats>> {
    let stats = service.get_stats(instance.id).await?;
    Ok(Json(stats))
}

#[get("")]
pub async fn get_trees_action(
    instance: CurrentInstance,
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let trees = service.get_trees(instance.id, &query, *user_id).await?;

    Ok(Json(loader.load_list(&trees).await?))
}

#[get("/trees.geojson")]
pub async fn get_trees_json_action(
    instance: CurrentInstance,
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    let trees = service.get_trees(instance.id, &query, *user_id).await?;

    Ok(crate::responders::geo_json::respond_with_trees(
        &trees, query.zoom,
    ))
}

#[get("/search.csv")]
pub async fn search_trees_csv_action(
    instance: CurrentInstance,
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    let trees = service.get_trees(instance.id, &query, *user_id).await?;

    crate::responders::csv::trees_to_csv(trees, "trees")
}

#[get("/search.geojson")]
pub async fn search_trees_json_action(
    instance: CurrentInstance,
    query: Query<GetTreesRequest>,
    user_id: OptionalUserId,
    service: Injected<TreeService>,
) -> Result<HttpResponse> {
    let trees = service.get_trees(instance.id, &query, *user_id).await?;

    Ok(crate::responders::geo_json::respond_with_trees_download(
        &trees,
    ))
}

#[get("/updated")]
pub async fn get_updated_trees_action(
    instance: CurrentInstance,
    query: Query<PaginationQuery>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut trees = service
        .get_recently_updated(instance.id, cursor, limit + 1)
        .await?;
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

#[put("/{id:\\d+}/position")]
pub async fn move_tree_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<MoveRequestPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .move_tree(instance.id, path.id, *user_id, payload.lat, payload.lon)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/replace")]
pub async fn replace_tree_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<ReplaceTreeRequestPayload>,
    service: Injected<TreeService>,
) -> Result<Json<TreeList>> {
    let trees = service
        .replace_tree(ReplaceTreeRequest {
            id: path.id,
            instance_id: instance.id,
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

#[put("/{id:\\d+}")]
pub async fn update_tree_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateTreeRequestPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_tree(
            instance.id,
            UpdateTreeRequest {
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
            },
        )
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[patch("/{id:\\d+}")]
pub async fn update_tree_partial_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateTreePartialPayload>,
    service: Injected<TreeService>,
    iam: Injected<IamService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let res = update_tree_partial(
        instance.id,
        path.id,
        *user_id,
        payload.into_inner(),
        &service,
        &iam,
        &loader,
    )
    .await?;

    Ok(Json(res))
}

async fn update_tree_partial(
    instance_id: u64,
    tree_id: u64,
    user_id: u64,
    payload: UpdateTreePartialPayload,
    service: &TreeService,
    iam: &IamService,
    loader: &TreeLoader,
) -> Result<SingleTreeResponse> {
    let tree = match (payload.species, payload.state) {
        (None, None) => return Err(Error::BadRequest),
        (Some(species), state) => {
            iam.require_permission(user_id, TreeCreate::NAME).await?;

            let updated = service
                .update_species(instance_id, tree_id, species, user_id)
                .await?;

            match state {
                Some(state) => {
                    service
                        .update_state(instance_id, tree_id, state, user_id)
                        .await?
                }
                None => updated,
            }
        }
        (None, Some(state)) => {
            service
                .update_state(instance_id, tree_id, state, user_id)
                .await?
        }
    };

    loader.load_single(&tree).await
}

#[put("/{id:\\d+}/circumference")]
pub async fn update_tree_circumference_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateCircumferencePayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_circumference(instance.id, path.id, payload.value, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/diameter")]
pub async fn update_tree_diameter_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateDiameterPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_diameter(instance.id, path.id, payload.value, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/height")]
pub async fn update_tree_height_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateHeightPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_height(instance.id, path.id, payload.value, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/location")]
pub async fn update_tree_location_action(
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateLocationPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let tree = service
        .update_location(instance.id, path.id, payload.lat, payload.lon, *user_id)
        .await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[put("/{id:\\d+}/thumbnail")]
pub async fn update_tree_thumbnail_action(
    user_id: RequirePermission<PhotoManage>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<ThumbnailPayload>,
    tree_service: Injected<TreeService>,
    service: Injected<TreeFileService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    let file_id = payload.file.parse().map_err(|_| Error::BadImage)?;

    let tree = service.set_thumbnail(path.id, file_id, *user_id).await?;

    let res = loader.load_single(&tree).await?;

    Ok(Json(res))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tree::TreeState;
    use crate::infra::database::Value;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> (AppState, TreeService, IamService, TreeLoader) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<TreeService>()
            .expect("Error creating TreeService");
        let iam = state
            .build::<IamService>()
            .expect("Error creating IamService");
        let loader = state
            .build::<TreeLoader>()
            .expect("Error creating TreeLoader");

        (state, service, iam, loader)
    }

    async fn seed_tree_and_user(state: &AppState, tree_id: u64, user_id: u64) {
        state
            .database
            .execute_sql(
                "INSERT INTO users (id, email, name, picture, role) VALUES (?, 'u@example.com', 'User', '', 'user')",
                &[Value::from(user_id)],
            )
            .await
            .expect("Error inserting user.");

        state
            .database
            .execute_sql(
                "INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (?, 40.0, 44.0, 'Birch', 'alive', 0, 0, ?, ?)",
                &[Value::from(tree_id), Value::from(user_id), Value::from(user_id)],
            )
            .await
            .expect("Error inserting tree.");
    }

    #[tokio::test]
    async fn test_update_tree_partial_rejects_empty_payload() {
        let (_state, service, iam, loader) = setup().await;

        let err = update_tree_partial(
            1,
            1,
            1,
            UpdateTreePartialPayload {
                species: None,
                state: None,
            },
            &service,
            &iam,
            &loader,
        )
        .await
        .expect_err("Empty payload should fail.");

        assert!(matches!(err, Error::BadRequest));
    }

    #[tokio::test]
    async fn test_update_tree_partial_updates_state_without_tree_create() {
        let (state, service, iam, loader) = setup().await;
        seed_tree_and_user(&state, 1001, 42).await;

        let res = update_tree_partial(
            1,
            1001,
            42,
            UpdateTreePartialPayload {
                species: None,
                state: Some(TreeState::Dead),
            },
            &service,
            &iam,
            &loader,
        )
        .await
        .expect("State update should succeed for any authenticated user.");

        assert_eq!(res.state, "dead");
    }

    #[tokio::test]
    async fn test_update_tree_partial_rejects_species_without_permission() {
        let (state, service, iam, loader) = setup().await;
        seed_tree_and_user(&state, 1002, 43).await;

        let err = update_tree_partial(
            1,
            1002,
            43,
            UpdateTreePartialPayload {
                species: Some("Oak".to_string()),
                state: Some(TreeState::Dead),
            },
            &service,
            &iam,
            &loader,
        )
        .await
        .expect_err("Species update without tree:create should fail.");

        assert!(matches!(err, Error::AccessDenied));

        let tree = service.get_tree(1002).await.expect("Tree should exist.");

        assert_eq!(tree.state, TreeState::Alive);
        assert_eq!(tree.species, "Birch");
    }

    #[tokio::test]
    async fn test_update_tree_partial_updates_species_and_state_with_permission() {
        let (state, service, iam, loader) = setup().await;
        seed_tree_and_user(&state, 1003, 44).await;
        iam.assign_role(44, "admin")
            .await
            .expect("Error assigning role.");

        let res = update_tree_partial(
            1,
            1003,
            44,
            UpdateTreePartialPayload {
                species: Some("Oak".to_string()),
                state: Some(TreeState::Stump),
            },
            &service,
            &iam,
            &loader,
        )
        .await
        .expect("Species and state update should succeed with tree:create.");

        assert_eq!(res.species, "Oak");
        assert_eq!(res.state, "stump");
    }

    async fn seed_file_and_tag(state: &AppState, tree_id: u64, file_id: u64, user_id: u64) {
        state
            .database
            .execute_sql(
                "INSERT INTO files (id, instance_id, kind, status, is_visible, created_at, created_by) VALUES (?, 1, 'photo', 'ready', 1, 0, ?)",
                &[Value::from(file_id), Value::from(user_id)],
            )
            .await
            .expect("Error inserting file.");

        state
            .database
            .execute_sql(
                "INSERT INTO trees_files (tree_id, file_id, sort_order, added_at, added_by) VALUES (?, ?, 0, 0, ?)",
                &[Value::from(tree_id), Value::from(file_id), Value::from(user_id)],
            )
            .await
            .expect("Error inserting tree file link.");

        state
            .database
            .execute_sql(
                "INSERT INTO tags (instance_id, entity_type, entity_id, key, value, added_at, added_by) VALUES (1, 'tree', ?, 'osm:id', '123', 0, ?)",
                &[Value::from(tree_id), Value::from(user_id)],
            )
            .await
            .expect("Error inserting tag.");
    }

    #[tokio::test]
    async fn test_update_diameter_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1004, 45).await;
        seed_file_and_tag(&state, 1004, 5001, 45).await;

        let updated = service
            .update_diameter(1, 1004, 0.45, 45)
            .await
            .expect("Diameter update should succeed.");

        let res = loader
            .load_single(&updated)
            .await
            .expect("TreeLoader::load_single should succeed.");

        assert_eq!(res.diameter, Some(0.45));
        assert_eq!(res.files.len(), 1);
        assert_eq!(res.files[0].id, "5001");
        assert_eq!(res.tags.len(), 1);
        assert_eq!(res.tags[0].key, "osm:id");
        assert_eq!(res.tags[0].value, "123");
        assert!(res.users.iter().any(|u| u.id == "45"));
    }

    #[tokio::test]
    async fn test_update_diameter_confirmation_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1005, 46).await;
        seed_file_and_tag(&state, 1005, 5002, 46).await;

        service
            .update_diameter(1, 1005, 0.5, 46)
            .await
            .expect("Initial diameter update should succeed.");

        let confirmed = service
            .update_diameter(1, 1005, 0.5, 46)
            .await
            .expect("Confirming existing diameter should succeed.");

        let res = loader
            .load_single(&confirmed)
            .await
            .expect("TreeLoader::load_single should succeed after confirmation.");

        assert_eq!(res.diameter, Some(0.5));
        assert_eq!(res.files.len(), 1);
        assert_eq!(res.tags.len(), 1);
    }

    fn assert_loaded_relations(res: &SingleTreeResponse, file_id: &str, user_id: &str) {
        assert_eq!(res.files.len(), 1);
        assert_eq!(res.files[0].id, file_id);
        assert_eq!(res.tags.len(), 1);
        assert_eq!(res.tags[0].key, "osm:id");
        assert_eq!(res.tags[0].value, "123");
        assert!(res.users.iter().any(|u| u.id == user_id));
    }

    #[tokio::test]
    async fn test_update_circumference_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1006, 47).await;
        seed_file_and_tag(&state, 1006, 5003, 47).await;

        let updated = service
            .update_circumference(1, 1006, 1.25, 47)
            .await
            .expect("Circumference update should succeed.");

        let res = loader
            .load_single(&updated)
            .await
            .expect("TreeLoader::load_single should succeed.");

        assert_eq!(res.circumference, Some(1.25));
        assert_loaded_relations(&res, "5003", "47");
    }

    #[tokio::test]
    async fn test_update_height_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1007, 48).await;
        seed_file_and_tag(&state, 1007, 5004, 48).await;

        let updated = service
            .update_height(1, 1007, 12.5, 48)
            .await
            .expect("Height update should succeed.");

        let res = loader
            .load_single(&updated)
            .await
            .expect("TreeLoader::load_single should succeed.");

        assert_eq!(res.height, Some(12.5));
        assert_loaded_relations(&res, "5004", "48");
    }

    #[tokio::test]
    async fn test_update_species_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1008, 49).await;
        seed_file_and_tag(&state, 1008, 5005, 49).await;

        let updated = service
            .update_species(1, 1008, "Oak".to_string(), 49)
            .await
            .expect("Species update should succeed.");

        let res = loader
            .load_single(&updated)
            .await
            .expect("TreeLoader::load_single should succeed.");

        assert_eq!(res.species, "Oak");
        assert_loaded_relations(&res, "5005", "49");
    }

    #[tokio::test]
    async fn test_update_location_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1009, 50).await;
        seed_file_and_tag(&state, 1009, 5006, 50).await;

        let updated = service
            .update_location(1, 1009, 40.15, 44.52, 50)
            .await
            .expect("Location update should succeed.");

        let res = loader
            .load_single(&updated)
            .await
            .expect("TreeLoader::load_single should succeed.");

        assert_eq!(res.lat, 40.15);
        assert_eq!(res.lon, 44.52);
        assert_loaded_relations(&res, "5006", "50");
    }

    #[tokio::test]
    async fn test_update_state_and_load_single_succeeds() {
        let (state, service, _iam, loader) = setup().await;
        seed_tree_and_user(&state, 1010, 51).await;
        seed_file_and_tag(&state, 1010, 5007, 51).await;

        let updated = service
            .update_state(1, 1010, TreeState::Dead, 51)
            .await
            .expect("State update should succeed.");

        let res = loader
            .load_single(&updated)
            .await
            .expect("TreeLoader::load_single should succeed.");

        assert_eq!(res.state, "dead");
        assert_loaded_relations(&res, "5007", "51");
    }
}
