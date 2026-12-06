use crate::actions::oauth::schemas::*;
use crate::domain::iam::IamService;
use crate::domain::instance::InstanceService;
use crate::domain::user::UserService;
use crate::infra::secrets::{require_secret, EnvVar};
use crate::infra::tokens::TokenClaims;
use crate::services::app::{AppState, CurrentInstance, Permission, TreeRead, UserId};
use crate::services::Injected;
use crate::utils::get_timestamp;
use actix_web::{get, http::header, post, web, HttpRequest, HttpResponse};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashMap;

fn encode_oauth_jwt<T: Serialize>(claims: &T) -> crate::types::Result<String> {
    let secret = require_secret(EnvVar::JwtSecret)?;
    let key = EncodingKey::from_secret(secret.as_bytes());
    encode(&Header::default(), claims, &key).map_err(Into::into)
}

fn decode_oauth_jwt<T: DeserializeOwned>(token: &str) -> crate::types::Result<T> {
    let secret = require_secret(EnvVar::JwtSecret)?;
    let key = DecodingKey::from_secret(secret.as_bytes());
    let data = decode::<T>(token, &key, &Validation::default())?;
    Ok(data.claims)
}

#[get("/.well-known/oauth-protected-resource/mcp/{domain}")]
pub async fn protected_resource_metadata_action(
    req: HttpRequest,
    domain: web::Path<String>,
    instances: Injected<InstanceService>,
) -> HttpResponse {
    let domain = domain.into_inner().to_lowercase();

    if instances.validate_instance(&domain).await.is_err() {
        return HttpResponse::NotFound().finish();
    }

    let base = api_base_url(&req);

    HttpResponse::Ok().json(ProtectedResourceMetadata {
        resource: format!("{base}/mcp/{domain}"),
        authorization_servers: vec![format!("{base}/oauth/{domain}")],
        bearer_methods_supported: vec!["header"],
        scopes_supported: vec![OAUTH_SCOPE],
    })
}

#[get("/.well-known/oauth-authorization-server/oauth/{domain}")]
pub async fn authorization_server_metadata_action(
    req: HttpRequest,
    domain: web::Path<String>,
    instances: Injected<InstanceService>,
) -> HttpResponse {
    let domain = domain.into_inner().to_lowercase();

    if instances.validate_instance(&domain).await.is_err() {
        return HttpResponse::NotFound().finish();
    }

    let base = api_base_url(&req);

    HttpResponse::Ok().json(AuthorizationServerMetadata {
        issuer: format!("{base}/oauth/{domain}"),
        authorization_endpoint: format!("https://{domain}/oauth/authorize"),
        token_endpoint: format!("{base}/oauth/token"),
        registration_endpoint: format!("{base}/oauth/register"),
        response_types_supported: vec!["code"],
        grant_types_supported: vec!["authorization_code", "refresh_token"],
        code_challenge_methods_supported: vec!["S256"],
        token_endpoint_auth_methods_supported: vec!["none"],
        scopes_supported: vec![OAUTH_SCOPE],
    })
}

#[post("/register")]
pub async fn register_client_action(payload: web::Json<RegisterClientRequest>) -> HttpResponse {
    let req = payload.into_inner();

    if req.redirect_uris.is_empty() || !req.redirect_uris.iter().all(|u| is_valid_redirect_uri(u)) {
        return oauth_error(
            "invalid_redirect_uri",
            "At least one valid redirect_uri is required.",
        );
    }

    let client_name = req
        .client_name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "MCP Client".to_string());

    let grant_types = req.grant_types.unwrap_or_else(|| {
        vec![
            "authorization_code".to_string(),
            "refresh_token".to_string(),
        ]
    });
    let response_types = req
        .response_types
        .unwrap_or_else(|| vec!["code".to_string()]);
    let token_endpoint_auth_method = req
        .token_endpoint_auth_method
        .unwrap_or_else(|| "none".to_string());

    let now = get_timestamp();
    let claims = OAuthClientClaims {
        typ: "oauth_client".to_string(),
        client_name: client_name.clone(),
        redirect_uris: req.redirect_uris.clone(),
        iat: now,
        exp: now + CLIENT_TTL_SECS,
    };

    let client_id = match encode_oauth_jwt(&claims) {
        Ok(id) => id,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    HttpResponse::Created().json(RegisterClientResponse {
        client_id,
        client_name,
        redirect_uris: req.redirect_uris,
        grant_types,
        response_types,
        token_endpoint_auth_method,
    })
}

#[post("/approve")]
pub async fn approve_oauth_action(
    user_id: UserId,
    instance: CurrentInstance,
    iam_service: Injected<IamService>,
    user_service: Injected<UserService>,
    payload: web::Json<ApproveOAuthRequest>,
) -> HttpResponse {
    let req = payload.into_inner();
    let _scope = req.scope;

    let user = match user_service.get_user(*user_id).await {
        Ok(u) => u,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    if user.instance_id != instance.id {
        return HttpResponse::Forbidden().finish();
    }

    if iam_service
        .require_permission(*user_id, TreeRead::NAME)
        .await
        .is_err()
    {
        return HttpResponse::Forbidden().finish();
    }

    if req.code_challenge.trim().is_empty() {
        return oauth_error("invalid_request", "code_challenge is required.");
    }

    if req.code_challenge_method.as_deref() != Some("S256") {
        return oauth_error("invalid_request", "code_challenge_method must be S256.");
    }

    let client_claims = match decode_oauth_jwt::<OAuthClientClaims>(&req.client_id) {
        Ok(c) if c.typ == "oauth_client" => c,
        _ => return oauth_error("invalid_client", "Invalid or expired client_id."),
    };

    if !client_claims.redirect_uris.contains(&req.redirect_uri) {
        return oauth_error(
            "invalid_request",
            "redirect_uri does not match registered client redirect_uris.",
        );
    }

    let now = get_timestamp();
    let code_claims = OAuthCodeClaims {
        typ: "oauth_code".to_string(),
        sub: user_id.to_string(),
        instance_id: instance.id,
        client_id: req.client_id,
        redirect_uri: req.redirect_uri.clone(),
        code_challenge: req.code_challenge,
        code_challenge_method: "S256".to_string(),
        exp: now + CODE_TTL_SECS,
    };

    let code = match encode_oauth_jwt(&code_claims) {
        Ok(c) => c,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    HttpResponse::Ok().json(ApproveOAuthResponse {
        code,
        redirect_uri: req.redirect_uri,
        state: req.state,
    })
}

fn parse_token_request(req: &HttpRequest, body: &[u8]) -> Result<TokenRequest, HttpResponse> {
    let is_json = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| ct.to_ascii_lowercase().contains("application/json"))
        .unwrap_or(false);

    if is_json {
        return serde_json::from_slice::<TokenRequest>(body)
            .map_err(|_| oauth_error("invalid_request", "Invalid JSON token request."));
    }

    let params: HashMap<String, String> = url::form_urlencoded::parse(body).into_owned().collect();

    let grant_type = params
        .get("grant_type")
        .cloned()
        .ok_or_else(|| oauth_error("invalid_request", "Missing grant_type."))?;

    Ok(TokenRequest {
        grant_type,
        code: params.get("code").cloned(),
        redirect_uri: params.get("redirect_uri").cloned(),
        client_id: params.get("client_id").cloned(),
        code_verifier: params.get("code_verifier").cloned(),
        refresh_token: params.get("refresh_token").cloned(),
    })
}

#[post("/token")]
pub async fn token_action(
    req: HttpRequest,
    body: web::Bytes,
    state: web::Data<AppState>,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
) -> HttpResponse {
    let token_req = match parse_token_request(&req, &body) {
        Ok(r) => r,
        Err(resp) => return resp,
    };

    let (user_id, instance_id, client_id) = match token_req.grant_type.as_str() {
        "authorization_code" => {
            let Some(code) = token_req.code.as_deref() else {
                return oauth_error("invalid_request", "Missing code.");
            };
            let Some(redirect_uri) = token_req.redirect_uri.as_deref() else {
                return oauth_error("invalid_request", "Missing redirect_uri.");
            };
            let Some(code_verifier) = token_req.code_verifier.as_deref() else {
                return oauth_error("invalid_request", "Missing code_verifier.");
            };

            let code_claims = match decode_oauth_jwt::<OAuthCodeClaims>(code) {
                Ok(c) if c.typ == "oauth_code" => c,
                _ => return oauth_error("invalid_grant", "Invalid or expired authorization code."),
            };

            if let Some(cid) = token_req.client_id.as_deref() {
                if cid != code_claims.client_id {
                    return oauth_error("invalid_grant", "client_id mismatch.");
                }
            }

            if redirect_uri != code_claims.redirect_uri {
                return oauth_error("invalid_grant", "redirect_uri mismatch.");
            }

            if code_claims.code_challenge_method != "S256"
                || !verify_pkce_s256(code_verifier, &code_claims.code_challenge)
            {
                return oauth_error("invalid_grant", "Invalid PKCE code_verifier.");
            }

            let Ok(uid) = code_claims.sub.parse::<u64>() else {
                return oauth_error("invalid_grant", "Invalid subject in authorization code.");
            };

            (uid, code_claims.instance_id, code_claims.client_id)
        }
        "refresh_token" => {
            let Some(refresh_token) = token_req.refresh_token.as_deref() else {
                return oauth_error("invalid_request", "Missing refresh_token.");
            };

            let refresh_claims = match decode_oauth_jwt::<OAuthRefreshClaims>(refresh_token) {
                Ok(c) if c.typ == "oauth_refresh" => c,
                _ => return oauth_error("invalid_grant", "Invalid or expired refresh_token."),
            };

            if let Some(cid) = token_req.client_id.as_deref() {
                if cid != refresh_claims.client_id {
                    return oauth_error("invalid_grant", "client_id mismatch.");
                }
            }

            let Ok(uid) = refresh_claims.sub.parse::<u64>() else {
                return oauth_error("invalid_grant", "Invalid subject in refresh_token.");
            };

            (uid, refresh_claims.instance_id, refresh_claims.client_id)
        }
        _ => {
            return oauth_error(
                "unsupported_grant_type",
                "Supported grant_type values are authorization_code and refresh_token.",
            );
        }
    };

    let user = match user_service.get_user(user_id).await {
        Ok(u) if u.instance_id == instance_id => u,
        _ => {
            return oauth_error(
                "invalid_grant",
                "User not found or does not belong to instance.",
            );
        }
    };

    if iam_service
        .require_permission(user.id, TreeRead::NAME)
        .await
        .is_err()
    {
        return oauth_error("invalid_grant", "User lacks required permission.");
    }

    let now = get_timestamp();

    let access_token = match state.tokens.encode(&TokenClaims {
        sub: user.id.to_string(),
        exp: now + ACCESS_TOKEN_TTL_SECS,
        instance_id: Some(instance_id),
    }) {
        Ok(t) => t,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    let refresh_token = match encode_oauth_jwt(&OAuthRefreshClaims {
        typ: "oauth_refresh".to_string(),
        sub: user.id.to_string(),
        instance_id,
        client_id,
        exp: now + REFRESH_TOKEN_TTL_SECS,
    }) {
        Ok(t) => t,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    HttpResponse::Ok()
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .insert_header((header::PRAGMA, "no-cache"))
        .json(TokenResponse {
            access_token,
            token_type: "Bearer",
            expires_in: ACCESS_TOKEN_TTL_SECS,
            refresh_token,
            scope: OAUTH_SCOPE,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{http::StatusCode, test, App};
    use serde_json::json;
    use std::sync::Arc;

    async fn seed_user_and_instance(
        state: &AppState,
        instance_id: u64,
        domain: &str,
        user_id: u64,
        grant_tree_read: bool,
    ) {
        use crate::infra::database::Value;
        use crate::services::Context;

        let db = state.database();

        db.execute_sql(
            "INSERT INTO instances (id, domain, name, description, email, enabled) VALUES (?, ?, ?, ?, ?, 1)",
            &[
                Value::from(instance_id as i64),
                Value::from(domain.to_string()),
                Value::from(format!("Instance {instance_id}")),
                Value::from("Test instance".to_string()),
                Value::from("admin@example.com".to_string()),
            ],
        )
        .await
        .expect("Error inserting instance.");

        db.execute_sql(
            "INSERT INTO users (id, instance_id, email, name, picture) VALUES (?, ?, ?, ?, ?)",
            &[
                Value::from(user_id as i64),
                Value::from(instance_id as i64),
                Value::from(format!("user{user_id}@example.com")),
                Value::from("Test User".to_string()),
                Value::from("https://example.com/pic.jpg".to_string()),
            ],
        )
        .await
        .expect("Error inserting user.");

        if grant_tree_read {
            db.execute_sql(
                "INSERT INTO user_roles (user_id, role_id) VALUES (?, 'viewer')",
                &[Value::from(user_id as i64)],
            )
            .await
            .expect("Error inserting user_role.");
        }
    }

    #[actix_web::test]
    async fn full_oauth_flow_succeeds_and_rejects_bad_pkce() {
        let state = Arc::new(
            AppState::new()
                .await
                .expect("Error creating state.")
                .session()
                .await
                .expect("Error creating session."),
        );

        seed_user_and_instance(&state, 10, "yerevan.example.com", 101, true).await;

        let user_jwt = state
            .tokens
            .encode(&TokenClaims {
                sub: "101".to_string(),
                exp: get_timestamp() + 3600,
                instance_id: Some(10),
            })
            .expect("Error encoding user JWT.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state.clone()))
                .configure(crate::actions::oauth::oauth_well_known_router)
                .service(web::scope("/oauth").configure(crate::actions::oauth::oauth_router))
                .service(
                    web::scope("/api/oauth").configure(crate::actions::oauth::oauth_api_router),
                ),
        )
        .await;

        // 1. Protected resource metadata
        let req = test::TestRequest::get()
            .uri("/.well-known/oauth-protected-resource/mcp/yerevan.example.com")
            .insert_header(("Host", "api.treemaps.app"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(
            body["authorization_servers"],
            json!(["http://api.treemaps.app/oauth/yerevan.example.com"])
        );

        // 2. Authorization server metadata
        let req = test::TestRequest::get()
            .uri("/.well-known/oauth-authorization-server/oauth/yerevan.example.com")
            .insert_header(("Host", "api.treemaps.app"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(
            body["authorization_endpoint"],
            json!("https://yerevan.example.com/oauth/authorize")
        );

        // 3. Dynamic client registration
        let req = test::TestRequest::post()
            .uri("/oauth/register")
            .set_json(json!({
                "client_name": "Claude Desktop",
                "redirect_uris": ["http://127.0.0.1:54321/callback"]
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::CREATED);
        let reg_body: serde_json::Value = test::read_body_json(resp).await;
        let client_id = reg_body["client_id"]
            .as_str()
            .expect("Expected client_id")
            .to_string();

        // 4. Approve authorization
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

        let req = test::TestRequest::post()
            .uri("/api/oauth/approve")
            .insert_header(("Origin", "https://yerevan.example.com"))
            .insert_header(("Authorization", format!("Bearer {user_jwt}")))
            .set_json(json!({
                "client_id": client_id,
                "redirect_uri": "http://127.0.0.1:54321/callback",
                "code_challenge": challenge,
                "code_challenge_method": "S256",
                "state": "xyz123"
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let approve_body: serde_json::Value = test::read_body_json(resp).await;
        let code = approve_body["code"]
            .as_str()
            .expect("Expected code")
            .to_string();
        assert_eq!(approve_body["state"], json!("xyz123"));

        // 5a. Token exchange with wrong PKCE verifier fails
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "authorization_code")
            .append_pair("code", &code)
            .append_pair("redirect_uri", "http://127.0.0.1:54321/callback")
            .append_pair("client_id", &client_id)
            .append_pair(
                "code_verifier",
                "wrong-verifier-that-is-at-least-43-characters-long",
            )
            .finish();
        let req = test::TestRequest::post()
            .uri("/oauth/token")
            .insert_header(("Content-Type", "application/x-www-form-urlencoded"))
            .set_payload(form)
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

        // 5b. Token exchange with valid PKCE verifier succeeds (form-urlencoded)
        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "authorization_code")
            .append_pair("code", &code)
            .append_pair("redirect_uri", "http://127.0.0.1:54321/callback")
            .append_pair("client_id", &client_id)
            .append_pair("code_verifier", verifier)
            .finish();
        let req = test::TestRequest::post()
            .uri("/oauth/token")
            .insert_header(("Content-Type", "application/x-www-form-urlencoded"))
            .set_payload(form)
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let token_body: serde_json::Value = test::read_body_json(resp).await;
        let access_token = token_body["access_token"]
            .as_str()
            .expect("Expected access_token");
        let refresh_token = token_body["refresh_token"]
            .as_str()
            .expect("Expected refresh_token")
            .to_string();
        let decoded = state
            .tokens
            .decode(access_token)
            .expect("Expected valid access token");
        assert_eq!(decoded.sub, "101");
        assert_eq!(decoded.instance_id, Some(10));

        // 6. Refresh token grant succeeds (JSON body)
        let req = test::TestRequest::post()
            .uri("/oauth/token")
            .set_json(json!({
                "grant_type": "refresh_token",
                "refresh_token": refresh_token,
                "client_id": client_id
            }))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
        let refresh_body: serde_json::Value = test::read_body_json(resp).await;
        assert!(refresh_body["access_token"].as_str().is_some());
    }
}
