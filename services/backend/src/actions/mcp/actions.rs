use crate::actions::mcp::schemas::*;
use crate::domain::iam::IamService;
use crate::domain::instance::InstanceService;
use crate::domain::journal::Source;
use crate::domain::mcp_token::McpTokenService;
use crate::domain::user::UserService;
use crate::services::app::{AppState, ContextExt};
use crate::services::mcp::{McpEra, McpService};
use actix_web::{delete, get, post, web, HttpRequest, HttpResponse};
use log::debug;
use serde_json::Value;

#[post("/{token}")]
pub async fn mcp_handler(
    req: HttpRequest,
    token: web::Path<String>,
    state: web::Data<AppState>,
    payload: web::Json<JsonRpcRequest>,
) -> HttpResponse {
    let token = token.into_inner();
    let request = payload.into_inner();
    let era = detect_era(&request);
    let id = request.id.clone().unwrap_or(Value::Null);

    let state = state.get_ref().clone().with_source(Source::Mcp);

    let Ok(mcp_tokens) = state.build::<McpTokenService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(user_service) = state.build::<UserService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(instance_service) = state.build::<InstanceService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(iam_service) = state.build::<IamService>() else {
        return HttpResponse::InternalServerError().finish();
    };
    let Ok(mcp_service) = state.build::<McpService>() else {
        return HttpResponse::InternalServerError().finish();
    };

    let Ok(mcp_token) = mcp_tokens.authenticate(&token).await else {
        return HttpResponse::Unauthorized().json(JsonRpcResponse::error(
            id,
            -32001,
            "Authentication required",
        ));
    };

    let Ok(user) = user_service.get_user(mcp_token.user_id).await else {
        return HttpResponse::Unauthorized().json(JsonRpcResponse::error(
            id,
            -32001,
            "Authentication required",
        ));
    };

    let instance = match instance_service.get_by_id(user.instance_id).await {
        Ok(instance) => instance,
        Err(_) => {
            return HttpResponse::Forbidden().json(JsonRpcResponse::error(
                id,
                -32003,
                "Access denied",
            ));
        }
    };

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

    if request.method == "tools/call" {
        let tool_name = request
            .params
            .as_ref()
            .and_then(|params| params.get("name"))
            .and_then(Value::as_str);

        if let Some(permission) = tool_name.and_then(required_permission) {
            if iam_service
                .require_permission(user.id, permission)
                .await
                .is_err()
            {
                return HttpResponse::Forbidden().json(JsonRpcResponse::error(
                    id,
                    -32003,
                    "Access denied",
                ));
            }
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

#[get("/{token}")]
pub async fn mcp_get_not_allowed() -> HttpResponse {
    HttpResponse::MethodNotAllowed().finish()
}

#[delete("/{token}")]
pub async fn mcp_delete_not_allowed() -> HttpResponse {
    HttpResponse::MethodNotAllowed().finish()
}

#[post("")]
pub async fn mcp_root_not_found(payload: web::Json<JsonRpcRequest>) -> HttpResponse {
    let id = payload.into_inner().id.unwrap_or(Value::Null);
    HttpResponse::NotFound().json(JsonRpcResponse::error(
        id,
        -32004,
        "MCP token is required in path: /mcp/{token}",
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
    use crate::domain::mcp_token::models::IDLE_TTL_SECS;
    use crate::infra::database::Value as DbValue;
    use crate::services::{AppState, Context, ContextExt};
    use crate::utils::get_timestamp;
    use actix_web::{http::StatusCode, test, App};
    use serde_json::json;
    use std::sync::Arc;

    struct Seeded {
        state: AppState,
        tokens: McpTokenService,
    }

    async fn setup_mcp_app() -> Seeded {
        let state = AppState::new()
            .await
            .expect("Error creating state.")
            .session()
            .await
            .expect("Error creating session.");

        let db = state.database();

        for (id, domain, enabled) in [
            (1_i64, "public.example.com", 1_i64),
            (2_i64, "other.example.com", 1_i64),
            (3_i64, "disabled.example.com", 0_i64),
        ] {
            db.execute_sql(
                "INSERT INTO instances (id, domain, name, description, email, enabled, is_private) VALUES (?, ?, ?, '', 'admin@example.com', ?, 0)",
                &[
                    DbValue::from(id),
                    DbValue::from(domain.to_string()),
                    DbValue::from(format!("Instance {id}")),
                    DbValue::from(enabled),
                ],
            )
            .await
            .expect("Error inserting instance.");
        }

        for (id, instance_id) in [(101_i64, 1_i64), (301_i64, 1_i64), (401_i64, 3_i64)] {
            db.execute_sql(
                "INSERT INTO users (id, instance_id, email, name, picture) VALUES (?, ?, ?, '', '')",
                &[
                    DbValue::from(id),
                    DbValue::from(instance_id),
                    DbValue::from(format!("user{id}@example.com")),
                ],
            )
            .await
            .expect("Error inserting user.");
        }

        for (user_id, role) in [(101_i64, "viewer"), (301_i64, "admin"), (401_i64, "viewer")] {
            db.execute_sql(
                "INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)",
                &[DbValue::from(user_id), DbValue::from(role.to_string())],
            )
            .await
            .expect("Error inserting user_role.");
        }

        for (id, instance_id, height, added_by) in [
            (1_i64, 1_i64, 30.0_f64, 101_i64),
            (2_i64, 2_i64, 50.0_f64, 101_i64),
        ] {
            db.execute_sql(
                "INSERT INTO trees (id, instance_id, lat, lon, species, height, state, added_at, updated_at, updated_by, added_by) VALUES (?, ?, 40.0, 44.0, 'Birch', ?, 'alive', 0, 0, ?, ?)",
                &[
                    DbValue::from(id),
                    DbValue::from(instance_id),
                    DbValue::from(height),
                    DbValue::from(added_by),
                    DbValue::from(added_by),
                ],
            )
            .await
            .expect("Error inserting tree.");
        }

        db.execute_sql(
            "INSERT INTO chatbot_alerts (id, instance_id, created_at, created_by, status) VALUES (5001, 2, 0, 0, 'new')",
            &[],
        )
        .await
        .expect("Error inserting alert.");

        let tokens = state
            .build::<McpTokenService>()
            .expect("Error building McpTokenService.");

        Seeded { state, tokens }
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

    fn tools_call(name: &str, arguments: serde_json::Value) -> serde_json::Value {
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": arguments
            }
        })
    }

    #[actix_web::test]
    async fn rejects_invalid_tokens_and_unsupported_methods() {
        let Seeded { state, tokens } = setup_mcp_app().await;
        let state = Arc::new(state);

        let (plaintext, token) = tokens
            .create(101, "expiring")
            .await
            .expect("Error creating token.");

        let old = get_timestamp() - IDLE_TTL_SECS - 1;
        state
            .database()
            .execute_sql(
                "UPDATE mcp_tokens SET created_at = ?, last_used_at = ? WHERE id = ?",
                &[
                    DbValue::from(old),
                    DbValue::from(old),
                    DbValue::from(token.id),
                ],
            )
            .await
            .expect("Error expiring token.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/mcp").configure(crate::actions::mcp::mcp_router)),
        )
        .await;

        let req = test::TestRequest::post()
            .uri("/mcp/unknown")
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["error"]["code"], json!(-32001));

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{plaintext}"))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        let req = test::TestRequest::post()
            .uri("/mcp")
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(
            body["error"]["message"],
            json!("MCP token is required in path: /mcp/{token}")
        );

        let req = test::TestRequest::get()
            .uri(&format!("/mcp/{plaintext}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);

        let req = test::TestRequest::delete()
            .uri(&format!("/mcp/{plaintext}"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED);
    }

    #[actix_web::test]
    async fn enforces_instance_scope_and_tool_permissions() {
        let Seeded { state, tokens } = setup_mcp_app().await;
        let state = Arc::new(state);

        let (viewer_token, viewer_record) = tokens
            .create(101, "viewer")
            .await
            .expect("Error creating viewer token.");
        let (admin_token, _) = tokens
            .create(301, "admin")
            .await
            .expect("Error creating admin token.");
        let (disabled_token, _) = tokens
            .create(401, "disabled")
            .await
            .expect("Error creating disabled token.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .service(web::scope("/mcp").configure(crate::actions::mcp::mcp_router)),
        )
        .await;

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{viewer_token}"))
            .set_json(tools_call("list_tallest", json!({})))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: serde_json::Value = test::read_body_json(resp).await;
        let content = body["result"]["content"][0]["text"]
            .as_str()
            .expect("Expected tool text.");
        let trees: Vec<serde_json::Value> =
            serde_json::from_str(content).expect("Expected tree JSON.");
        assert_eq!(trees.len(), 1);
        assert_eq!(trees[0]["id"], json!(1));

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{viewer_token}"))
            .set_json(tools_call("list_alerts", json!({})))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["error"]["code"], json!(-32003));

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{admin_token}"))
            .set_json(tools_call("list_alerts", json!({})))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{viewer_token}"))
            .set_json(tools_call("get_alert", json!({ "id": 5001 })))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body["result"]["isError"], json!(true));
        assert!(body["result"]["content"][0]["text"]
            .as_str()
            .expect("Expected tool text.")
            .contains("Alert not found"));

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{disabled_token}"))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);

        let (counter_token, counter_record) = tokens
            .create(101, "counter")
            .await
            .expect("Error creating counter token.");

        let req = test::TestRequest::post()
            .uri(&format!("/mcp/{counter_token}"))
            .set_json(init_payload())
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let listed = tokens.list(101).await.expect("Error listing tokens.");
        let viewer = listed
            .iter()
            .find(|token| token.id == viewer_record.id)
            .expect("Expected the viewer token.");
        assert!(viewer.request_count >= 3);
        assert!(viewer.last_used_at.is_some());

        let counter = listed
            .iter()
            .find(|token| token.id == counter_record.id)
            .expect("Expected the counter token.");
        assert_eq!(counter.request_count, 1);
        assert!(counter.last_used_at.is_some());
    }
}
