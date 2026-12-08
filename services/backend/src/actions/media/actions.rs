use super::schemas::{AddMediaPayload, MediaListResponse, MediaPath};
use crate::domain::file::parse_file_ids;
use crate::domain::iam::IamService;
use crate::domain::media::{MediaEntity, MediaService};
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::app::{
    CurrentInstance, Permission, PhotoCreate, PhotoRead, RequireAccess, UserId, WaterManage,
};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::web::{Json, Path};
use actix_web::{get, post, FromRequest, HttpRequest, HttpResponse};

fn parse_entity_type(raw: &str) -> Result<MediaEntity> {
    MediaEntity::parse(raw)
        .ok_or_else(|| Error::BadRequestMessage(format!("Unknown media entity type: {raw}")))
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

    async fn seed_ready_file(state: &AppState, id: u64, created_by: u64) {
        let files = state
            .build::<FileRepository>()
            .expect("Error creating FileRepository.");

        files
            .add(&File {
                id,
                instance_id: 1,
                created_at: 1000,
                created_by,
                kind: FileKind::Photo,
                status: FileStatus::Ready,
                is_visible: true,
                ..Default::default()
            })
            .await
            .expect("Error adding file.");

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

        seed_ready_file(&state, 101, 7).await;
        seed_ready_file(&state, 102, 7).await;
        seed_ready_file(&state, 103, 7).await;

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

        seed_ready_file(&state, 201, 7).await;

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
