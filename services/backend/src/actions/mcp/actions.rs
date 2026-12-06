use crate::actions::mcp::schemas::*;
use crate::actions::oauth::schemas::api_base_url;
use crate::domain::iam::IamService;
use crate::domain::instance::InstanceService;
use crate::domain::user::UserService;
use crate::services::app::{AppState, ContextExt, OptionalUserId, Permission, TreeRead};
use crate::services::mcp::{McpEra, McpService};
use actix_web::{delete, get, http::header, post, web, HttpRequest, HttpResponse};
use log::debug;
use serde_json::Value;

#[post("/{domain}")]
pub async fn mcp_handler(
    req: HttpRequest,
    domain: web::Path<String>,
    user_id: OptionalUserId,
    state: web::Data<AppState>,
    payload: web::Json<JsonRpcRequest>,
) -> HttpResponse {
    let domain = domain.into_inner().to_lowercase();
    let request = payload.into_inner();
    let era = detect_era(&request);
    let id = request.id.clone().unwrap_or(Value::Null);

    let Ok(instance_service) = state.build::<InstanceService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(user_service) = state.build::<UserService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(iam_service) = state.build::<IamService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(mcp_service) = state.build::<McpService>() else {
        return HttpResponse::InternalServerError().finish();
    };

    let instance = match instance_service.validate_instance(&domain).await {
        Ok(inst) => inst,
        Err(_) => {
            return HttpResponse::NotFound().json(JsonRpcResponse::error(
                id,
                -32004,
                "Instance not found",
            ));
        }
    };

    let base = api_base_url(&req);
    let www_authenticate = format!(
        "Bearer resource_metadata=\"{base}/.well-known/oauth-protected-resource/mcp/{domain}\""
    );

    if *user_id == 0 {
        return HttpResponse::Unauthorized()
            .insert_header((header::WWW_AUTHENTICATE, www_authenticate))
            .json(JsonRpcResponse::error(
                id,
                -32001,
                "Authentication required",
            ));
    }

    let user = match user_service.get_user(*user_id).await {
        Ok(u) => u,
        Err(_) => {
            return HttpResponse::Unauthorized()
                .insert_header((header::WWW_AUTHENTICATE, www_authenticate))
                .json(JsonRpcResponse::error(
                    id,
                    -32001,
                    "Authentication required",
                ));
        }
    };

    if user.instance_id != instance.id {
        return HttpResponse::Forbidden().json(JsonRpcResponse::error(id, -32003, "Access denied"));
    }

    if iam_service
        .require_permission(*user_id, TreeRead::NAME)
        .await
        .is_err()
    {
        return HttpResponse::Forbidden().json(JsonRpcResponse::error(id, -32003, "Access denied"));
    }

    debug!(
        "MCP incoming method: {}, era: {:?}, instance: {}",
        request.method, era, instance.domain
    );

    if era == McpEra::Modern {
        if !is_known_modern_method(&request.method) {
            return HttpResponse::NotFound().json(JsonRpcResponse::error(
                id,
                METHOD_NOT_FOUND,
                "Method not found",
            ));
        }

        if let Err(response) =
            validate_modern_headers(&id, &request.method, request.params.as_ref(), req.headers())
        {
            return HttpResponse::BadRequest().json(response);
        }
    }

    match mcp_service.handle_message(request, era, instance.id).await {
        Some(response) => HttpResponse::Ok().json(response),
        None => {
            debug!("MCP notification accepted");
            HttpResponse::Accepted().finish()
        }
    }
}

#[get("/{domain}")]
pub async fn mcp_get_not_allowed() -> HttpResponse {
    HttpResponse::MethodNotAllowed().finish()
}

#[delete("/{domain}")]
pub async fn mcp_delete_not_allowed() -> HttpResponse {
    HttpResponse::MethodNotAllowed().finish()
}

#[post("")]
pub async fn mcp_root_not_found(payload: web::Json<JsonRpcRequest>) -> HttpResponse {
    let id = payload.into_inner().id.unwrap_or(Value::Null);
    HttpResponse::NotFound().json(JsonRpcResponse::error(
        id,
        -32004,
        "Instance domain is required in path: /mcp/{domain}",
    ))
}

#[get("")]
pub async fn mcp_root_get_not_allowed() -> HttpResponse {
    HttpResponse::MethodNotAllowed().finish()
}

#[delete("")]
pub async fn mcp_root_delete_not_allowed() -> HttpResponse {
    HttpResponse::MethodNotAllowed().finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api_token::ApiTokenService;
    use crate::infra::tokens::TokenClaims;
    use crate::services::{AppState, Context, ContextExt};
    use crate::utils::get_timestamp;
    use actix_web::{http::StatusCode, test, App};
    use serde_json::json;
    use std::sync::Arc;

    async fn setup_mcp_app() -> AppState {
        let state = AppState::new()
            .await
            .expect("Error creating state.")
            .session()
            .await
            .expect("Error creating session.");

        let db = state.database();

        use crate::infra::database::Value as DbValue;

        for (id, domain) in [(1_i64, "public.example.com"), (2_i64, "other.example.com")] {
            db.execute_sql(
                "INSERT INTO instances (id, domain, name, description, email, enabled, is_private) VALUES (?, ?, ?, '', 'admin@example.com', 1, 0)",
                &[
                    DbValue::from(id),
                    DbValue::from(domain.to_string()),
                    DbValue::from(format!("Instance {id}")),
                ],
            )
            .await
            .expect("Error inserting instance.");
        }

        // User 101 in instance 1 WITH tree:read
        db.execute_sql(
            "INSERT INTO users (id, instance_id, email, name, picture) VALUES (101, 1, 'u101@example.com', 'User 101', '')",
            &[],
        )
        .await
        .expect("Error inserting user 101.");

        // User 102 in instance 1 WITHOUT tree:read
        db.execute_sql(
            "INSERT INTO users (id, instance_id, email, name, picture) VALUES (102, 1, 'u102@example.com', 'User 102', '')",
            &[],
        )
        .await
        .expect("Error inserting user 102.");

        // User 201 in instance 2 WITH tree:read
        db.execute_sql(
            "INSERT INTO users (id, instance_id, email, name, picture) VALUES (201, 2, 'u201@example.com', 'User 201', '')",
            &[],
        )
        .await
        .expect("Error inserting user 201.");

        db.execute_sql(
            "INSERT INTO user_roles (user_id, role_id) VALUES (101, 'viewer')",
            &[],
        )
        .await
        .expect("Error inserting user_role 101.");
        db.execute_sql(
            "INSERT INTO user_roles (user_id, role_id) VALUES (201, 'viewer')",
            &[],
        )
        .await
        .expect("Error inserting user_role 201.");

        state
    }

    fn init_payload() -> serde_json::Value {
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25"
            }
        })
    }

    #[actix_web::test]
    async fn mcp_handler_enforces_auth_instance_and_permissions() {
        let state = Arc::new(setup_mcp_app().await);
        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/mcp").configure(crate::actions::mcp::mcp_router)),
        )
        .await;

        // 401 when unauthenticated (even on public instance), with WWW-Authenticate
        let req = test::TestRequest::post()
            .uri("/mcp/public.example.com")
            .insert_header(("Host", "api.treemaps.app"))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        let www_auth = resp
            .headers()
            .get(header::WWW_AUTHENTICATE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        assert!(www_auth.contains(
            "resource_metadata=\"http://api.treemaps.app/.well-known/oauth-protected-resource/mcp/public.example.com\""
        ));

        // 404 for unknown domain
        let req = test::TestRequest::post()
            .uri("/mcp/unknown.example.com")
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);

        // 404 for root /mcp without domain
        let req = test::TestRequest::post()
            .uri("/mcp")
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);

        // 403 when user lacks TreeRead
        let jwt_no_perm = state
            .tokens
            .encode(&TokenClaims {
                sub: "102".to_string(),
                exp: get_timestamp() + 3600,
                instance_id: Some(1),
            })
            .expect("Error encoding JWT.");
        let req = test::TestRequest::post()
            .uri("/mcp/public.example.com")
            .insert_header(("Authorization", format!("Bearer {jwt_no_perm}")))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // 403 when user belongs to another instance (JWT)
        let jwt_other = state
            .tokens
            .encode(&TokenClaims {
                sub: "201".to_string(),
                exp: get_timestamp() + 3600,
                instance_id: Some(2),
            })
            .expect("Error encoding JWT.");
        let req = test::TestRequest::post()
            .uri("/mcp/public.example.com")
            .insert_header(("Authorization", format!("Bearer {jwt_other}")))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        // 200 when authenticated with JWT + TreeRead + matching instance
        let jwt_ok = state
            .tokens
            .encode(&TokenClaims {
                sub: "101".to_string(),
                exp: get_timestamp() + 3600,
                instance_id: Some(1),
            })
            .expect("Error encoding JWT.");
        let req = test::TestRequest::post()
            .uri("/mcp/public.example.com")
            .insert_header(("Authorization", format!("Bearer {jwt_ok}")))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // 200 with tm_ API token for matching instance, 403 for mismatched instance
        let api_tokens = state
            .build::<ApiTokenService>()
            .expect("Error building ApiTokenService.");
        let (tm_token, _) = api_tokens
            .create(101, "mcp-bot")
            .await
            .expect("Error creating API token.");

        let req = test::TestRequest::post()
            .uri("/mcp/public.example.com")
            .insert_header(("Authorization", format!("Bearer {tm_token}")))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let req = test::TestRequest::post()
            .uri("/mcp/other.example.com")
            .insert_header(("Authorization", format!("Bearer {tm_token}")))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }
}
