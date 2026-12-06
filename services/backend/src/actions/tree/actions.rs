use super::schemas::AddTreePayload;
use super::schemas::*;
use crate::actions::pagination::{
    parse_pair_cursor, parse_u64_cursor, take_page_with_has_more, PaginationQuery,
};
use crate::actions::tree::schemas::ObservationRead;
use crate::domain::file::parse_file_ids;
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
    CurrentInstance, OptionalUserId, PhotoCreate, RequireAccess, RequirePermission, TreeCreate,
    TreeRead, UserId,
};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::tree_loader::SingleTreeResponse;
use crate::services::tree_loader::{TreeList, TreeLoader};
use crate::services::Injected;
use crate::types::Result;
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<TreeService>,
) -> Result<Json<TreeStats>> {
    let stats = service.get_stats(instance.id).await?;
    Ok(Json(stats))
}

#[get("")]
pub async fn get_trees_action(
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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
    _access: RequireAccess<TreeRead>,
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

#[patch("/{id:\\d+}")]
pub async fn update_tree_partial_action(
    user_id: RequirePermission<TreeCreate>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    payload: Json<UpdateTreePartialPayload>,
    service: Injected<TreeService>,
    loader: Injected<TreeLoader>,
) -> Result<Json<SingleTreeResponse>> {
    let res = update_tree_partial(
        instance.id,
        path.id,
        *user_id,
        payload.into_inner(),
        &service,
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
    loader: &TreeLoader,
) -> Result<SingleTreeResponse> {
    let tree = service
        .update_tree(
            instance_id,
            UpdateTreeRequest {
                id: tree_id,
                lat: payload.lat,
                lon: payload.lon,
                species: payload.species,
                notes: payload.notes,
                height: payload.height,
                circumference: payload.circumference,
                diameter: payload.diameter,
                state: payload.state,
                user_id,
                year: payload.year,
                address: payload.address,
            },
        )
        .await?;

    loader.load_single(&tree).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::journal::repository::JournalRepository;
    use crate::domain::journal::{Action, EntityKind};
    use crate::domain::tree::TreeState;
    use crate::infra::database::Value;
    use crate::services::{AppState, ContextExt};
    use crate::types::Error;

    async fn setup() -> (AppState, TreeService, TreeLoader) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<TreeService>()
            .expect("Error creating TreeService");
        let loader = state
            .build::<TreeLoader>()
            .expect("Error creating TreeLoader");

        (state, service, loader)
    }

    async fn seed_tree_and_user(state: &AppState, tree_id: u64, user_id: u64) {
        state
            .database
            .execute_sql(
                "INSERT INTO users (id, email, name, picture) VALUES (?, 'u@example.com', 'User', '')",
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
        let (_state, service, loader) = setup().await;

        let err = update_tree_partial(
            1,
            1,
            1,
            UpdateTreePartialPayload::default(),
            &service,
            &loader,
        )
        .await
        .expect_err("Empty payload should fail.");

        assert!(matches!(err, Error::BadRequest));
    }

    #[tokio::test]
    async fn test_update_tree_partial_rejects_unpaired_lat_lon() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1001, 42).await;

        let err_lat = update_tree_partial(
            1,
            1001,
            42,
            UpdateTreePartialPayload {
                lat: Some(40.1),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect_err("lat without lon should fail.");

        assert!(matches!(err_lat, Error::BadRequest));

        let err_lon = update_tree_partial(
            1,
            1001,
            42,
            UpdateTreePartialPayload {
                lon: Some(44.1),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect_err("lon without lat should fail.");

        assert!(matches!(err_lon, Error::BadRequest));
    }

    #[tokio::test]
    async fn test_update_tree_partial_updates_species_and_state() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1003, 44).await;

        let res = update_tree_partial(
            1,
            1003,
            44,
            UpdateTreePartialPayload {
                species: Some("Oak".to_string()),
                state: Some(TreeState::Stump),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Species and state update should succeed.");

        assert_eq!(res.species, "Oak");
        assert_eq!(res.state, "stump");
    }

    #[tokio::test]
    async fn test_update_tree_partial_clears_measurements_with_zero() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1004, 45).await;

        update_tree_partial(
            1,
            1004,
            45,
            UpdateTreePartialPayload {
                height: Some(12.5),
                diameter: Some(0.45),
                circumference: Some(125.0),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Initial measurement update should succeed.");

        let cleared = update_tree_partial(
            1,
            1004,
            45,
            UpdateTreePartialPayload {
                height: Some(0.0),
                diameter: Some(0.0),
                circumference: Some(0.0),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Clearing measurements with 0 should succeed.");

        assert_eq!(cleared.height, None);
        assert_eq!(cleared.diameter, None);
        assert_eq!(cleared.circumference, None);

        // Sending 0.0 when already None should not emit Action::Confirmed.
        let journal = state
            .build::<JournalRepository>()
            .expect("Error creating JournalRepository");
        let before_count = journal
            .find_changes(EntityKind::Tree, 1004, None, None)
            .await
            .expect("Error reading journal.")
            .len();

        update_tree_partial(
            1,
            1004,
            45,
            UpdateTreePartialPayload {
                height: Some(0.0),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Zero on already-empty measurement should succeed.");

        let after_count = journal
            .find_changes(EntityKind::Tree, 1004, None, None)
            .await
            .expect("Error reading journal.")
            .len();

        assert_eq!(before_count, after_count);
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

    fn assert_loaded_relations(res: &SingleTreeResponse, file_id: &str, user_id: &str) {
        assert_eq!(res.files.len(), 1);
        assert_eq!(res.files[0].id, file_id);
        assert_eq!(res.tags.len(), 1);
        assert_eq!(res.tags[0].key, "osm:id");
        assert_eq!(res.tags[0].value, "123");
        assert!(res.users.iter().any(|u| u.id == user_id));
    }

    #[tokio::test]
    async fn test_update_diameter_confirmation_records_only_confirmed() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1005, 46).await;
        seed_file_and_tag(&state, 1005, 5002, 46).await;

        update_tree_partial(
            1,
            1005,
            46,
            UpdateTreePartialPayload {
                diameter: Some(0.5),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Initial diameter update should succeed.");

        let confirmed = update_tree_partial(
            1,
            1005,
            46,
            UpdateTreePartialPayload {
                diameter: Some(0.5),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Confirming existing diameter should succeed.");

        assert_eq!(confirmed.diameter, Some(0.5));
        assert_loaded_relations(&confirmed, "5002", "46");

        let journal = state
            .build::<JournalRepository>()
            .expect("Error creating JournalRepository");
        let entries: Vec<_> = journal
            .list_since(1, Some(EntityKind::Tree), 0, 0, 100)
            .await
            .expect("Error reading journal.")
            .into_iter()
            .filter(|entry| entry.entity_id == 1005)
            .collect();

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].action, Action::Updated);
        assert_eq!(entries[1].action, Action::Confirmed);
    }

    #[tokio::test]
    async fn test_update_circumference_fixes_cm_and_loads_relations() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1006, 47).await;
        seed_file_and_tag(&state, 1006, 5003, 47).await;

        let res = update_tree_partial(
            1,
            1006,
            47,
            UpdateTreePartialPayload {
                circumference: Some(125.0),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Circumference update should succeed.");

        assert_eq!(res.circumference, Some(1.25));
        assert_loaded_relations(&res, "5003", "47");
    }

    #[tokio::test]
    async fn test_update_height_and_load_single_succeeds() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1007, 48).await;
        seed_file_and_tag(&state, 1007, 5004, 48).await;

        let res = update_tree_partial(
            1,
            1007,
            48,
            UpdateTreePartialPayload {
                height: Some(12.5),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Height update should succeed.");

        assert_eq!(res.height, Some(12.5));
        assert_loaded_relations(&res, "5004", "48");
    }

    #[tokio::test]
    async fn test_update_location_and_load_single_succeeds() {
        let (state, service, loader) = setup().await;
        seed_tree_and_user(&state, 1009, 50).await;
        seed_file_and_tag(&state, 1009, 5006, 50).await;

        let res = update_tree_partial(
            1,
            1009,
            50,
            UpdateTreePartialPayload {
                lat: Some(40.15),
                lon: Some(44.52),
                address: Some("123 Main St".to_string()),
                ..Default::default()
            },
            &service,
            &loader,
        )
        .await
        .expect("Location update should succeed.");

        assert_eq!(res.lat, 40.15);
        assert_eq!(res.lon, 44.52);
        assert_loaded_relations(&res, "5006", "50");
    }

    async fn seed_private_instance_and_users(state: &AppState) -> (String, String) {
        use crate::domain::api_token::ApiTokenService;
        use crate::services::Context;

        state
            .database()
            .execute_sql(
                "INSERT INTO instances (id, domain, name, description, email, enabled, is_private) VALUES (10, 'private.example.com', 'Private', 'Private test instance', 'admin@example.com', 1, 1)",
                &[],
            )
            .await
            .expect("Error inserting private instance.");

        state
            .database()
            .execute_sql("INSERT OR IGNORE INTO roles (id) VALUES ('nobody')", &[])
            .await
            .expect("Error inserting nobody role.");

        let tokens = state
            .build::<ApiTokenService>()
            .expect("Error creating ApiTokenService.");

        let mut created_tokens = Vec::new();

        for (user_id, email, role_id) in [
            (101_u64, "nobody@example.com", "nobody"),
            (102_u64, "user@example.com", "user"),
        ] {
            state
                .database()
                .execute_sql(
                    "INSERT INTO users (id, instance_id, email, name, picture) VALUES (?, 10, ?, 'Test User', '')",
                    &[
                        Value::from(user_id as i64),
                        Value::from(email.to_string()),
                    ],
                )
                .await
                .expect("Error inserting user.");

            state
                .database()
                .execute_sql(
                    "INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)",
                    &[
                        Value::from(user_id as i64),
                        Value::from(role_id.to_string()),
                    ],
                )
                .await
                .expect("Error assigning role.");

            let (plaintext, _token) = tokens
                .create(user_id, "test")
                .await
                .expect("Error creating API token.");

            created_tokens.push(plaintext);
        }

        let user_token = created_tokens.pop().expect("Missing user token.");
        let nobody_token = created_tokens.pop().expect("Missing nobody token.");

        (nobody_token, user_token)
    }

    #[tokio::test]
    async fn test_private_instance_tree_read_endpoints_enforce_permissions() {
        use actix_web::http::StatusCode;
        use actix_web::{test, web, App};
        use std::sync::Arc;

        let (state, _service, _loader) = setup().await;
        let (nobody_token, user_token) = seed_private_instance_and_users(&state).await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(Arc::new(state)))
                .service(get_tree_stats_action)
                .service(get_trees_json_action),
        )
        .await;

        let endpoints = ["/stats", "/trees.geojson?n=1&e=1&s=0&w=0&zoom=10"];

        for uri in endpoints {
            let unauth_req = test::TestRequest::get()
                .uri(uri)
                .insert_header(("Origin", "https://private.example.com"))
                .to_request();

            let unauth_resp = test::call_service(&app, unauth_req).await;

            assert_eq!(
                unauth_resp.status(),
                StatusCode::UNAUTHORIZED,
                "expected 401 unauthenticated for {uri}"
            );

            let nobody_req = test::TestRequest::get()
                .uri(uri)
                .insert_header(("Origin", "https://private.example.com"))
                .insert_header(("Authorization", format!("Bearer {nobody_token}")))
                .to_request();

            let nobody_resp = test::call_service(&app, nobody_req).await;

            assert_eq!(
                nobody_resp.status(),
                StatusCode::FORBIDDEN,
                "expected 403 for nobody role on {uri}"
            );

            let user_req = test::TestRequest::get()
                .uri(uri)
                .insert_header(("Origin", "https://private.example.com"))
                .insert_header(("Authorization", format!("Bearer {user_token}")))
                .to_request();

            let user_resp = test::call_service(&app, user_req).await;

            assert_eq!(
                user_resp.status(),
                StatusCode::OK,
                "expected 200 for user role on {uri}"
            );
        }
    }
}
