use actix_web::{http::header, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

pub const OAUTH_SCOPE: &str = "mcp:read";
pub const CLIENT_TTL_SECS: u64 = 10 * 365 * 86_400;
pub const CODE_TTL_SECS: u64 = 300;
pub const ACCESS_TOKEN_TTL_SECS: u64 = 3_600;
pub const REFRESH_TOKEN_TTL_SECS: u64 = 90 * 86_400;

#[derive(Debug, Serialize)]
pub struct ProtectedResourceMetadata {
    pub resource: String,
    pub authorization_servers: Vec<String>,
    pub bearer_methods_supported: Vec<&'static str>,
    pub scopes_supported: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct AuthorizationServerMetadata {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: String,
    pub response_types_supported: Vec<&'static str>,
    pub grant_types_supported: Vec<&'static str>,
    pub code_challenge_methods_supported: Vec<&'static str>,
    pub token_endpoint_auth_methods_supported: Vec<&'static str>,
    pub scopes_supported: Vec<&'static str>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterClientRequest {
    pub client_name: Option<String>,
    pub redirect_uris: Vec<String>,
    #[serde(default)]
    pub grant_types: Option<Vec<String>>,
    #[serde(default)]
    pub response_types: Option<Vec<String>>,
    #[serde(default)]
    pub token_endpoint_auth_method: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RegisterClientResponse {
    pub client_id: String,
    pub client_name: String,
    pub redirect_uris: Vec<String>,
    pub grant_types: Vec<String>,
    pub response_types: Vec<String>,
    pub token_endpoint_auth_method: String,
}

#[derive(Debug, Deserialize)]
pub struct ApproveOAuthRequest {
    pub client_id: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub code_challenge_method: Option<String>,
    pub state: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ApproveOAuthResponse {
    pub code: String,
    pub redirect_uri: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub grant_type: String,
    pub code: Option<String>,
    pub redirect_uri: Option<String>,
    pub client_id: Option<String>,
    pub code_verifier: Option<String>,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub refresh_token: String,
    pub scope: &'static str,
}

#[derive(Debug, Serialize)]
pub struct OAuthErrorResponse {
    pub error: &'static str,
    pub error_description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OAuthClientClaims {
    pub typ: String,
    pub client_name: String,
    pub redirect_uris: Vec<String>,
    pub iat: u64,
    pub exp: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OAuthCodeClaims {
    pub typ: String,
    pub sub: String,
    pub instance_id: u64,
    pub client_id: String,
    pub redirect_uri: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub exp: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OAuthRefreshClaims {
    pub typ: String,
    pub sub: String,
    pub instance_id: u64,
    pub client_id: String,
    pub exp: u64,
}

pub fn api_base_url(req: &HttpRequest) -> String {
    let info = req.connection_info();
    let host = info.host();

    if host.is_empty() {
        return "https://api.treemaps.app".to_string();
    }

    let scheme = info.scheme();
    format!("{scheme}://{host}")
}

pub fn authorization_endpoint_url(req: &HttpRequest, domain: &str) -> String {
    let info = req.connection_info();
    let scheme = if info.host().is_empty() {
        "https"
    } else {
        info.scheme()
    };

    let host_port = info
        .host()
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()))
        .map(|(_, port)| port);

    match host_port {
        Some(port) if !domain.contains(':') => {
            format!("{scheme}://{domain}:{port}/oauth/authorize")
        }
        _ => format!("{scheme}://{domain}/oauth/authorize"),
    }
}

pub fn is_valid_redirect_uri(uri: &str) -> bool {
    let Ok(parsed) = Url::parse(uri) else {
        return false;
    };

    !matches!(
        parsed.scheme().to_ascii_lowercase().as_str(),
        "javascript" | "data" | "vbscript"
    )
}

pub fn oauth_error(error: &'static str, description: impl Into<String>) -> HttpResponse {
    HttpResponse::BadRequest()
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .insert_header((header::PRAGMA, "no-cache"))
        .json(OAuthErrorResponse {
            error,
            error_description: description.into(),
        })
}

pub fn verify_pkce_s256(code_verifier: &str, code_challenge: &str) -> bool {
    if code_verifier.len() < 43 || code_verifier.len() > 128 {
        return false;
    }

    let digest = Sha256::digest(code_verifier.as_bytes());
    let encoded = base64url_encode(&digest);
    encoded == code_challenge
}

pub fn base64url_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((bytes.len() * 4).div_ceil(3));

    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);

        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        }

        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_rfc7636_s256_vector() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

        assert!(verify_pkce_s256(verifier, challenge));
        assert!(!verify_pkce_s256(
            "wrong-verifier-that-is-still-long-enough-43-chars",
            challenge
        ));
    }

    #[test]
    fn builds_authorization_endpoint_with_scheme_and_port() {
        use actix_web::test::TestRequest;

        let local_req = TestRequest::default()
            .insert_header(("Host", "127.0.0.1:8000"))
            .to_http_request();
        assert_eq!(
            authorization_endpoint_url(&local_req, "localhost"),
            "http://localhost:8000/oauth/authorize"
        );

        let prod_req = TestRequest::default()
            .insert_header(("Host", "api.treemaps.app"))
            .insert_header(("X-Forwarded-Proto", "https"))
            .to_http_request();
        assert_eq!(
            authorization_endpoint_url(&prod_req, "yerevan.treemaps.app"),
            "https://yerevan.treemaps.app/oauth/authorize"
        );
    }
}
