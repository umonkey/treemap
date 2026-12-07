use crate::domain::mcp_token::{McpToken, McpTokenService};
use crate::services::app::UserId;
use crate::services::Injected;
use crate::types::{Error, Result};
use crate::utils::get_timestamp;
use actix_web::{delete, get, post, web, HttpResponse};
use serde::{Deserialize, Serialize};

const MAX_NAME_LENGTH: usize = 100;

#[derive(Debug, Serialize)]
pub struct McpTokenRead {
    pub id: String,
    pub name: String,
    pub hint: String,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
    pub request_count: u64,
    pub expired: bool,
}

impl McpTokenRead {
    fn from_token(token: &McpToken, now: u64) -> Self {
        Self {
            id: token.id.to_string(),
            name: token.name.clone(),
            hint: token.token_hint.clone(),
            created_at: token.created_at,
            last_used_at: token.last_used_at,
            request_count: token.request_count,
            expired: token.is_expired(now),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct McpTokenList {
    pub tokens: Vec<McpTokenRead>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMcpTokenPayload {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct McpTokenCreated {
    pub id: String,
    pub name: String,
    pub hint: String,
    pub token: String,
    pub created_at: u64,
}

#[get("/tokens")]
pub async fn list_mcp_tokens_action(
    user_id: UserId,
    service: Injected<McpTokenService>,
) -> Result<web::Json<McpTokenList>> {
    let now = get_timestamp();
    let tokens = service
        .list(*user_id)
        .await?
        .iter()
        .map(|token| McpTokenRead::from_token(token, now))
        .collect();

    Ok(web::Json(McpTokenList { tokens }))
}

#[post("/tokens")]
pub async fn create_mcp_token_action(
    user_id: UserId,
    service: Injected<McpTokenService>,
    payload: web::Json<CreateMcpTokenPayload>,
) -> Result<HttpResponse> {
    let name = payload.name.trim();

    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(Error::BadRequestMessage(
            "Token name must be between 1 and 100 characters.".to_string(),
        ));
    }

    let (plaintext, token) = service.create(*user_id, name).await?;

    Ok(HttpResponse::Created().json(McpTokenCreated {
        id: token.id.to_string(),
        name: token.name,
        hint: token.token_hint,
        token: plaintext,
        created_at: token.created_at,
    }))
}

#[delete("/tokens/{id}")]
pub async fn delete_mcp_token_action(
    user_id: UserId,
    id: web::Path<u64>,
    service: Injected<McpTokenService>,
) -> Result<HttpResponse> {
    service.delete(*user_id, id.into_inner()).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::tokens::TokenClaims;
    use crate::services::{AppState, Context, ContextExt};
    use actix_web::{http::StatusCode, test, App};
    use serde_json::json;
    use std::sync::Arc;

    async fn setup() -> (Arc<AppState>, McpTokenService) {
        let state = AppState::new().await.expect("Error creating app state.");

        state
            .database()
            .execute_sql(
                "INSERT INTO instances (id, domain, name, description, email, enabled) VALUES (1, 'example.com', 'Example', '', 'admin@example.com', 1)",
                &[],
            )
            .await
            .expect("Error inserting instance.");

        state
            .database()
            .execute_sql(
                "INSERT INTO users (id, instance_id, email, name, picture) VALUES (101, 1, 'user@example.com', 'User', '')",
                &[],
            )
            .await
            .expect("Error inserting user.");

        let service = state
            .build::<McpTokenService>()
            .expect("Error building McpTokenService.");

        (Arc::new(state), service)
    }

    fn auth_header(state: &AppState) -> String {
        let jwt = state
            .tokens
            .encode(&TokenClaims {
                sub: "101".to_string(),
                exp: get_timestamp() + 3_600,
                instance_id: Some(1),
            })
            .expect("Error encoding JWT.");

        format!("Bearer {jwt}")
    }

    #[actix_web::test]
    async fn requires_authentication() {
        let (state, _) = setup().await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/mcp").configure(crate::actions::mcp::mcp_api_router)),
        )
        .await;

        let req = test::TestRequest::get().uri("/api/mcp/tokens").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn creates_lists_and_deletes_tokens_without_leaking_plaintext() {
        let (state, _) = setup().await;
        let auth = auth_header(&state);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/api/mcp").configure(crate::actions::mcp::mcp_api_router)),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/api/mcp/tokens")
            .insert_header(("Authorization", auth.clone()))
            .set_json(json!({ "name": "Laptop" }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);
        let created: serde_json::Value = test::read_body_json(resp).await;

        let plaintext = created["token"]
            .as_str()
            .expect("Expected a plaintext token.")
            .to_string();
        let id = created["id"]
            .as_str()
            .expect("Expected a string id.")
            .to_string();

        assert_eq!(created["name"], json!("Laptop"));
        assert_eq!(created["hint"].as_str().map(str::len), Some(9));
        assert_eq!(plaintext.len(), 43);

        let req = test::TestRequest::get()
            .uri("/api/mcp/tokens")
            .insert_header(("Authorization", auth.clone()))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let listed: serde_json::Value = test::read_body_json(resp).await;
        let tokens = listed["tokens"].as_array().expect("Expected a token list.");

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0]["id"], json!(id));
        assert!(tokens[0].get("token").is_none());
        assert!(!serde_json::to_string(&listed)
            .expect("Error serializing the response.")
            .contains(&plaintext));

        let req = test::TestRequest::delete()
            .uri(&format!("/api/mcp/tokens/{id}"))
            .insert_header(("Authorization", auth.clone()))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NO_CONTENT);

        let req = test::TestRequest::delete()
            .uri(&format!("/api/mcp/tokens/{id}"))
            .insert_header(("Authorization", auth))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NO_CONTENT);

        let req = test::TestRequest::get()
            .uri("/api/mcp/tokens")
            .insert_header(("Authorization", auth_header(&state)))
            .to_request();
        let resp = test::call_service(&app, req).await;
        let listed: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(listed["tokens"], json!([]));
    }

    #[actix_web::test]
    async fn rejects_invalid_names() {
        let (state, _) = setup().await;
        let auth = auth_header(&state);

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/mcp").configure(crate::actions::mcp::mcp_api_router)),
        )
        .await;

        let long_name = "a".repeat(MAX_NAME_LENGTH + 1);

        for name in ["", "   ", long_name.as_str()] {
            let req = test::TestRequest::post()
                .uri("/api/mcp/tokens")
                .insert_header(("Authorization", auth.clone()))
                .set_json(json!({ "name": name }))
                .to_request();
            let resp = test::call_service(&app, req).await;

            assert_eq!(resp.status(), StatusCode::BAD_REQUEST, "name: {name:?}");
        }
    }
}
