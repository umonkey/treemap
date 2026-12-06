use crate::domain::like::{LikeEntity, LikeService};
use crate::services::app::{CurrentInstance, UserId};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::web::Path;
use actix_web::{delete, head, post, HttpResponse};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct LikePath {
    pub entity_type: String,
    pub id: u64,
}

fn parse_entity_type(raw: &str) -> Result<LikeEntity> {
    LikeEntity::parse(raw)
        .ok_or_else(|| Error::BadRequestMessage(format!("Unknown like entity type: {raw}")))
}

#[head("/{entity_type}/{id:\\d+}")]
pub async fn check_like_action(
    instance: CurrentInstance,
    user_id: UserId,
    path: Path<LikePath>,
    service: Injected<LikeService>,
) -> Result<HttpResponse> {
    let entity_type = parse_entity_type(&path.entity_type)?;

    match service
        .has_like(instance.id, entity_type, path.id, *user_id)
        .await
    {
        Ok(true) => Ok(HttpResponse::NoContent().finish()),
        Ok(false) | Err(Error::UserNotFound) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => Err(err),
    }
}

#[post("/{entity_type}/{id:\\d+}")]
pub async fn add_like_action(
    instance: CurrentInstance,
    user_id: UserId,
    path: Path<LikePath>,
    service: Injected<LikeService>,
) -> Result<HttpResponse> {
    let entity_type = parse_entity_type(&path.entity_type)?;

    match service
        .like(instance.id, entity_type, path.id, *user_id)
        .await
    {
        Ok(()) => Ok(HttpResponse::NoContent().finish()),
        Err(Error::UserNotFound) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => Err(err),
    }
}

#[delete("/{entity_type}/{id:\\d+}")]
pub async fn remove_like_action(
    instance: CurrentInstance,
    user_id: UserId,
    path: Path<LikePath>,
    service: Injected<LikeService>,
) -> Result<HttpResponse> {
    let entity_type = parse_entity_type(&path.entity_type)?;

    match service
        .unlike(instance.id, entity_type, path.id, *user_id)
        .await
    {
        Ok(()) => Ok(HttpResponse::NoContent().finish()),
        Err(Error::UserNotFound) => Ok(HttpResponse::NotFound().finish()),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use crate::actions::like::like_router;
    use crate::domain::api_token::ApiTokenService;
    use crate::domain::tree::{Tree, TreeRepository};
    use crate::services::{AppState, ContextExt};
    use actix_web::http::StatusCode;
    use actix_web::test;
    use actix_web::web;
    use actix_web::App;
    use std::sync::Arc;

    async fn setup() -> (Arc<AppState>, String) {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));
        state
            .database
            .execute_sql("DELETE FROM likes", &[])
            .await
            .expect("Error clearing likes.");
        state
            .database
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled) VALUES (1, 'test.treemaps.app', 'Test', 'test@treemaps.app', 1)",
                &[],
            )
            .await
            .expect("Error creating test instance.");
        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO users (id, instance_id, email, name, picture) VALUES (7, 1, 'u7@example.com', 'User 7', ''), (42, 1, 'u42@example.com', 'User 42', '')",
                &[],
            )
            .await
            .expect("Error creating test users.");

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");
        trees
            .add(&Tree {
                id: 42,
                instance_id: 1,
                like_count: 0,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");

        let token_service = state
            .build::<ApiTokenService>()
            .expect("Error creating ApiTokenService.");
        let (plaintext, _token) = token_service
            .create(7, "test")
            .await
            .expect("Error creating test token.");

        (state, format!("Bearer {plaintext}"))
    }

    #[actix_web::test]
    async fn test_like_endpoints_for_tree_and_user() {
        let (state, auth) = setup().await;
        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled) VALUES (1, 'test.treemaps.app', 'Test', 'test@treemaps.app', 1)",
                &[],
            )
            .await
            .expect("Error creating test instance.");
        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO users (id, instance_id, email, name, picture) VALUES (7, 1, 'u7@example.com', 'User 7', ''), (42, 1, 'u42@example.com', 'User 42', '')",
                &[],
            )
            .await
            .expect("Error creating test users.");

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/api/likes").configure(like_router)),
        )
        .await;

        for (entity_type, expected_tree_likes) in [("tree", 1), ("user", 0)] {
            let uri = format!("/api/likes/{entity_type}/42");

            let req = test::TestRequest::default()
                .method(actix_web::http::Method::HEAD)
                .uri(&uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.as_str()))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::NOT_FOUND);

            let req = test::TestRequest::post()
                .uri(&uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.as_str()))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::NO_CONTENT);

            let req = test::TestRequest::default()
                .method(actix_web::http::Method::HEAD)
                .uri(&uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.as_str()))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::NO_CONTENT);

            let tree = trees
                .get(42)
                .await
                .expect("Error getting tree.")
                .expect("Expected tree.");
            assert_eq!(tree.like_count, expected_tree_likes);

            let req = test::TestRequest::delete()
                .uri(&uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.as_str()))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::NO_CONTENT);

            let req = test::TestRequest::default()
                .method(actix_web::http::Method::HEAD)
                .uri(&uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.as_str()))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::NOT_FOUND);

            let tree = trees
                .get(42)
                .await
                .expect("Error getting tree.")
                .expect("Expected tree.");
            assert_eq!(tree.like_count, 0);
        }
    }

    #[actix_web::test]
    async fn test_like_endpoints_reject_unknown_entity_and_unauthenticated() {
        let (state, auth) = setup().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/likes").configure(like_router)),
        )
        .await;

        let unauth_req = test::TestRequest::default()
            .method(actix_web::http::Method::HEAD)
            .uri("/api/likes/tree/42")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .to_request();
        let unauth_resp = test::call_service(&app, unauth_req).await;
        assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

        let bad_req = test::TestRequest::post()
            .uri("/api/likes/invalid/42")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", auth.as_str()))
            .to_request();
        let bad_resp = test::call_service(&app, bad_req).await;
        assert_eq!(bad_resp.status(), StatusCode::BAD_REQUEST);
    }

    #[actix_web::test]
    async fn test_like_endpoints_return_not_found_on_instance_mismatch() {
        let (state, auth) = setup().await;
        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO trees (id, instance_id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (99, 2, 0.0, 0.0, 'Oak', 'alive', 0, 0, 7, 7)",
                &[],
            )
            .await
            .expect("Error inserting cross-instance tree.");
        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO users (id, instance_id, email, name, picture) VALUES (99, 2, 'u99@example.com', 'User 99', '')",
                &[],
            )
            .await
            .expect("Error inserting cross-instance user.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/likes").configure(like_router)),
        )
        .await;

        for uri in ["/api/likes/tree/99", "/api/likes/user/99"] {
            let req = test::TestRequest::post()
                .uri(uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .insert_header(("Authorization", auth.as_str()))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        }
    }
}
