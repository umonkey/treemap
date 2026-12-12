use super::schemas::{AddMediaPayload, MediaListResponse, MediaPath};
use crate::actions::pagination::{parse_pair_cursor, take_page_with_has_more, PaginationQuery};
use crate::domain::file::{parse_file_ids, FileService};
use crate::domain::iam::IamService;
use crate::domain::media::{MediaEntity, MediaService};
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::app::{
    CurrentInstance, Permission, PhotoCreate, PhotoRead, RequireAccess, UserId, WaterManage,
};
use crate::services::photo_loader::{PhotoFeedResponse, PhotoLoader};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::web::{Json, Path, Query};
use actix_web::{get, post, FromRequest, HttpRequest, HttpResponse};

const DEFAULT_PAGE_SIZE: u64 = 50;
const MAX_PAGE_SIZE: u64 = 50;

fn parse_entity_type(raw: &str) -> Result<MediaEntity> {
    MediaEntity::parse(raw)
        .ok_or_else(|| Error::BadRequestMessage(format!("Unknown media entity type: {raw}")))
}

#[get("/recent")]
pub async fn list_recent_photos_action(
    _access: RequireAccess<PhotoRead>,
    instance: CurrentInstance,
    query: Query<PaginationQuery>,
    file_service: Injected<FileService>,
    loader: Injected<PhotoLoader>,
) -> Result<Json<PhotoFeedResponse>> {
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut items = file_service
        .list_recent(instance.id, cursor, limit + 1)
        .await?;
    let has_more = take_page_with_has_more(&mut items, limit);
    let next_cursor = if has_more {
        items
            .last()
            .map(|details| format!("{}:{}", details.file.created_at, details.file.id))
    } else {
        None
    };

    let feed = loader.load(&items, file_service.base_url()).await?;

    Ok(Json(feed.with_next_cursor(next_cursor)))
}

#[get("/{entity_type}/{id:\\d+}")]
pub async fn list_media_action(
    _access: RequireAccess<PhotoRead>,
    instance: CurrentInstance,
    path: Path<MediaPath>,
    media: Injected<MediaService>,
) -> Result<Json<MediaListResponse>> {
    let entity_type = parse_entity_type(&path.entity_type)?;
    let base_url = get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/");

    let files = media
        .list_files(instance.id, entity_type, path.id, &base_url)
        .await?;

    Ok(Json(MediaListResponse { files }))
}

#[post("/{entity_type}/{id:\\d+}")]
pub async fn add_media_action(
    req: HttpRequest,
    user_id: UserId,
    instance: CurrentInstance,
    path: Path<MediaPath>,
    payload: Json<AddMediaPayload>,
) -> Result<HttpResponse> {
    let entity_type = parse_entity_type(&path.entity_type)?;

    let permission = match entity_type {
        MediaEntity::Tree | MediaEntity::Alert => PhotoCreate::NAME,
        MediaEntity::Water => WaterManage::NAME,
    };

    let iam = Injected::<IamService>::extract(&req).await?;
    iam.require_permission(*user_id, permission).await?;

    let file_ids = parse_file_ids(&payload.files)?;
    let media = Injected::<MediaService>::extract(&req).await?;

    media
        .attach(instance.id, entity_type, path.id, *user_id, file_ids)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

#[cfg(test)]
mod tests {
    use crate::actions::media::media_router;
    use crate::domain::alert::AlertRepository;
    use crate::domain::api_token::ApiTokenService;
    use crate::domain::file::{File, FileKind, FileRepository, FileStatus};
    use crate::domain::media::{Media, MediaEntity, MediaRepository};
    use crate::domain::tree::{Tree, TreeRepository};
    use crate::domain::water::{WaterRepository, WaterSource, WaterStatus};
    use crate::services::{AppState, ContextExt};
    use actix_web::http::StatusCode;
    use actix_web::test;
    use actix_web::web;
    use actix_web::App;
    use serde_json::{json, Value};
    use std::sync::Arc;

    async fn setup() -> (Arc<AppState>, String) {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));

        for table in [
            "media",
            "chatbot_alerts",
            "water_source",
            "trees",
            "files_variants",
            "files",
            "user_roles",
            "role_permissions",
            "roles",
            "permissions",
        ] {
            state
                .database
                .execute_sql(&format!("DELETE FROM {table}"), &[])
                .await
                .expect("Error clearing table.");
        }

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled, is_private) VALUES (1, 'test.treemaps.app', 'Test', 'test@treemaps.app', 1, 0)",
                &[],
            )
            .await
            .expect("Error creating test instance.");

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO users (id, instance_id, email, name, picture) VALUES (7, 1, 'u7@example.com', 'User 7', '')",
                &[],
            )
            .await
            .expect("Error creating test user.");

        state
            .database
            .execute_sql(
                "INSERT INTO permissions (id) VALUES ('photo:read'), ('photo:create'), ('water:manage')",
                &[],
            )
            .await
            .expect("Error creating permissions.");

        state
            .database
            .execute_sql("INSERT INTO roles (id) VALUES ('viewer'), ('editor')", &[])
            .await
            .expect("Error creating roles.");

        state
            .database
            .execute_sql(
                "INSERT INTO role_permissions (role_id, permission_id) VALUES ('viewer', 'photo:read'), ('editor', 'photo:read'), ('editor', 'photo:create'), ('editor', 'water:manage')",
                &[],
            )
            .await
            .expect("Error creating role_permissions.");

        state
            .database
            .execute_sql(
                "INSERT INTO user_roles (user_id, role_id) VALUES (7, 'editor')",
                &[],
            )
            .await
            .expect("Error assigning role.");

        let token_service = state
            .build::<ApiTokenService>()
            .expect("Error creating ApiTokenService.");

        let (plaintext, _token) = token_service
            .create(7, "test")
            .await
            .expect("Error creating test token.");

        (state, format!("Bearer {plaintext}"))
    }

    fn ready_file(id: u64, created_by: u64) -> File {
        File {
            id,
            instance_id: 1,
            created_at: 1000,
            created_by,
            kind: FileKind::Photo,
            status: FileStatus::Ready,
            is_visible: true,
            ..Default::default()
        }
    }

    async fn seed_file(state: &AppState, file: File) {
        let files = state
            .build::<FileRepository>()
            .expect("Error creating FileRepository.");

        let id = file.id;

        files.add(&file).await.expect("Error adding file.");

        state
            .database
            .execute_sql(
                "INSERT INTO files_variants (file_id, name, key, mime_type, size_bytes, width, height, created_at) VALUES (?, 'small', ?, 'image/jpeg', 123, 100, 100, 1000)",
                &[
                    crate::infra::database::Value::from(id as i64),
                    crate::infra::database::Value::from(format!("files/{id}/small.jpg")),
                ],
            )
            .await
            .expect("Error adding file variant.");
    }

    #[actix_web::test]
    async fn test_media_endpoints_for_tree_water_alert() {
        let (state, auth) = setup().await;

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");
        trees
            .add(&Tree {
                id: 10,
                instance_id: 1,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");

        let water = state
            .build::<WaterRepository>()
            .expect("Error creating WaterRepository.");
        water
            .add(&WaterSource {
                id: 20,
                instance_id: 1,
                created_at: 1000,
                created_by: 7,
                updated_at: 1000,
                lat: 40.18,
                lon: 44.51,
                status: WaterStatus::Operational,
            })
            .await
            .expect("Error adding water source.");

        let alerts = state
            .build::<AlertRepository>()
            .expect("Error creating AlertRepository.");
        let alert = alerts
            .create(1, 7, 40.18, 44.51, "Needs water")
            .await
            .expect("Error adding alert.");

        seed_file(&state, ready_file(101, 7)).await;
        seed_file(&state, ready_file(102, 7)).await;
        seed_file(&state, ready_file(103, 7)).await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/api/media").configure(media_router)),
        )
        .await;

        // Unknown entity type returns 400.
        let req = test::TestRequest::get()
            .uri("/api/media/unknown/10")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", auth.clone()))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        // Attach and list for tree, water, alert.
        for (entity, entity_id, file_id) in [
            ("tree", 10u64, "101"),
            ("water", 20u64, "102"),
            ("alert", alert.id, "103"),
        ] {
            let post_req = test::TestRequest::post()
                .uri(&format!("/api/media/{entity}/{entity_id}"))
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.clone()))
                .set_json(json!({ "files": [file_id] }))
                .to_request();
            let post_resp = test::call_service(&app, post_req).await;
            assert_eq!(post_resp.status(), StatusCode::NO_CONTENT);

            let get_req = test::TestRequest::get()
                .uri(&format!("/api/media/{entity}/{entity_id}"))
                .insert_header(("Origin", "https://test.treemaps.app"))
                .to_request();
            let get_resp = test::call_service(&app, get_req).await;
            assert_eq!(get_resp.status(), StatusCode::OK);

            let body: Value = test::read_body_json(get_resp).await;
            let files = body["files"].as_array().expect("files array");
            assert_eq!(files.len(), 1);
            assert_eq!(files[0]["id"], file_id);
        }
    }

    #[actix_web::test]
    async fn test_recent_photos_includes_entities() {
        let (state, auth) = setup().await;

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");
        trees
            .add(&Tree {
                id: 10,
                instance_id: 1,
                species: "Platanus orientalis".to_string(),
                address: Some("Tamanyan str.".to_string()),
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");

        let water = state
            .build::<WaterRepository>()
            .expect("Error creating WaterRepository.");
        water
            .add(&WaterSource {
                id: 20,
                instance_id: 1,
                created_at: 1000,
                created_by: 7,
                updated_at: 1000,
                lat: 40.18,
                lon: 44.51,
                status: WaterStatus::Operational,
            })
            .await
            .expect("Error adding water source.");

        let alerts = state
            .build::<AlertRepository>()
            .expect("Error creating AlertRepository.");
        let alert = alerts
            .create(1, 7, 40.18, 44.51, "Needs water")
            .await
            .expect("Error adding alert.");

        seed_file(&state, ready_file(101, 7)).await;
        seed_file(&state, ready_file(102, 7)).await;
        seed_file(&state, ready_file(103, 7)).await;

        let media = state
            .build::<MediaRepository>()
            .expect("Error creating MediaRepository.");

        for (index, entity_type, entity_id, file_id) in [
            (1u64, MediaEntity::Tree, 10u64, 101u64),
            (2, MediaEntity::Water, 20, 102),
            (3, MediaEntity::Alert, alert.id, 103),
        ] {
            media
                .add(&Media {
                    id: index,
                    entity_type,
                    entity_id,
                    file_id,
                    sort_order: 0,
                    added_at: 1000,
                    added_by: 7,
                    deleted_at: None,
                    deleted_by: None,
                })
                .await
                .expect("Error linking file.");
        }

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/api/media").configure(media_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/api/media/recent")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", auth))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        let files = body["files"].as_array().expect("files array");
        assert_eq!(files.len(), 3);

        let file = |id: &str| {
            files
                .iter()
                .find(|file| file["id"].as_str() == Some(id))
                .expect("file")
        };

        let alert_id = alert.id.to_string();

        assert_eq!(file("101")["entity_type"].as_str(), Some("tree"));
        assert_eq!(file("101")["entity_id"].as_str(), Some("10"));
        assert_eq!(file("102")["entity_type"].as_str(), Some("water"));
        assert_eq!(file("102")["entity_id"].as_str(), Some("20"));
        assert_eq!(file("103")["entity_type"].as_str(), Some("alert"));
        assert_eq!(file("103")["entity_id"].as_str(), Some(alert_id.as_str()));

        let users = body["users"].as_array().expect("users array");
        assert!(users.iter().any(|user| user["id"].as_str() == Some("7")));

        let trees = body["trees"].as_array().expect("trees array");
        assert_eq!(trees.len(), 1);
        assert_eq!(trees[0]["id"].as_str(), Some("10"));
        assert_eq!(trees[0]["species"].as_str(), Some("Platanus orientalis"));
        assert_eq!(trees[0]["address"].as_str(), Some("Tamanyan str."));

        let alerts = body["alerts"].as_array().expect("alerts array");
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0]["id"].as_str(), Some(alert_id.as_str()));

        let water_sources = body["water_sources"]
            .as_array()
            .expect("water_sources array");
        assert_eq!(water_sources.len(), 1);
        assert_eq!(water_sources[0]["id"].as_str(), Some("20"));
        assert_eq!(water_sources[0]["status"].as_str(), Some("operational"));
    }

    #[actix_web::test]
    async fn test_recent_photos_filters_orders_and_paginates() {
        let (state, auth) = setup().await;

        let file_at = |id: u64, created_at: u64| File {
            created_at,
            ..ready_file(id, 7)
        };

        seed_file(&state, file_at(1, 1000)).await;
        seed_file(&state, file_at(2, 2000)).await;
        seed_file(&state, file_at(3, 2000)).await;

        let mut deleted = file_at(4, 3000);
        deleted.deleted_at = Some(3001);
        seed_file(&state, deleted).await;

        let mut unready = file_at(5, 4000);
        unready.status = FileStatus::Processing;
        seed_file(&state, unready).await;

        let mut video = file_at(6, 5000);
        video.kind = FileKind::Video;
        seed_file(&state, video).await;

        let mut other_instance = file_at(7, 6000);
        other_instance.instance_id = 2;
        seed_file(&state, other_instance).await;

        let mut hidden = file_at(8, 7000);
        hidden.is_visible = false;
        seed_file(&state, hidden).await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/api/media").configure(media_router)),
        )
        .await;

        let first_req = test::TestRequest::get()
            .uri("/api/media/recent?limit=2")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", auth.clone()))
            .to_request();
        let first_resp = test::call_service(&app, first_req).await;
        assert_eq!(first_resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(first_resp).await;
        let ids: Vec<&str> = body["files"]
            .as_array()
            .expect("files array")
            .iter()
            .map(|file| file["id"].as_str().expect("file id"))
            .collect();
        assert_eq!(ids, vec!["3", "2"]);

        let cursor = body["next_cursor"]
            .as_str()
            .expect("next cursor")
            .to_string();
        assert_eq!(cursor, "2000:2");

        let second_req = test::TestRequest::get()
            .uri(&format!("/api/media/recent?limit=2&cursor={cursor}"))
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", auth))
            .to_request();
        let second_resp = test::call_service(&app, second_req).await;
        assert_eq!(second_resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(second_resp).await;
        let ids: Vec<&str> = body["files"]
            .as_array()
            .expect("files array")
            .iter()
            .map(|file| file["id"].as_str().expect("file id"))
            .collect();
        assert_eq!(ids, vec!["1"]);
        assert!(body.get("next_cursor").is_none());
    }

    #[actix_web::test]
    async fn test_post_media_requires_entity_permission() {
        let (state, auth) = setup().await;

        // Remove water:manage from editor role.
        state
            .database
            .execute_sql(
                "DELETE FROM role_permissions WHERE role_id = 'editor' AND permission_id = 'water:manage'",
                &[],
            )
            .await
            .expect("Error removing water:manage permission.");

        let water = state
            .build::<WaterRepository>()
            .expect("Error creating WaterRepository.");
        water
            .add(&WaterSource {
                id: 21,
                instance_id: 1,
                created_at: 1000,
                created_by: 7,
                updated_at: 1000,
                lat: 40.18,
                lon: 44.51,
                status: WaterStatus::Operational,
            })
            .await
            .expect("Error adding water source.");

        seed_file(&state, ready_file(201, 7)).await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/api/media").configure(media_router)),
        )
        .await;

        let post_req = test::TestRequest::post()
            .uri("/api/media/water/21")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", auth))
            .set_json(json!({ "files": ["201"] }))
            .to_request();
        let post_resp = test::call_service(&app, post_req).await;
        assert_eq!(post_resp.status(), StatusCode::FORBIDDEN);
    }
}
