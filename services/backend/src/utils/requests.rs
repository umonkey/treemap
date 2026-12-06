use crate::types::{Error, Result};
use actix_web::HttpRequest;
use url::Url;

enum CdnType {
    Cloudflare,
    CDN77,
    Other,
}

fn guess_cdn_type(request: &HttpRequest) -> CdnType {
    if let Some(via) = request.headers().get("via") {
        if let Ok(value) = via.to_str() {
            if value.contains("cdn77") {
                return CdnType::CDN77;
            }
        }
    }

    if request.headers().contains_key("cf-connecting-ip") {
        return CdnType::Cloudflare;
    }

    CdnType::Other
}

pub fn get_remote_addr(request: &HttpRequest) -> Option<String> {
    let header = match guess_cdn_type(request) {
        CdnType::Cloudflare => "cf-connecting-ip",
        CdnType::CDN77 => "x-real-ip",
        CdnType::Other => {
            return request
                .connection_info()
                .realip_remote_addr()
                .map(str::to_string);
        }
    };

    request
        .headers()
        .get(header)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

pub fn get_user_agent(request: &HttpRequest) -> Option<String> {
    if let Some(header) = request.headers().get("user-agent") {
        if let Ok(value) = header.to_str() {
            return Some(value.to_string());
        }
    }

    None
}

pub fn get_request_domain(request: &HttpRequest) -> Result<String> {
    let header = request.headers().get("origin").ok_or_else(|| {
        Error::BadRequestMessage("Origin header is required to identify the instance.".to_string())
    })?;

    let value = header
        .to_str()
        .map_err(|_| Error::BadRequestMessage("Invalid Origin header.".to_string()))?
        .trim();

    if value.is_empty() || value == "null" {
        return Err(Error::BadRequestMessage(
            "Origin header is required to identify the instance.".to_string(),
        ));
    }

    let url = Url::parse(value)
        .map_err(|_| Error::BadRequestMessage("Invalid Origin URL.".to_string()))?;

    let host = url
        .host_str()
        .filter(|h| !h.is_empty())
        .ok_or_else(|| Error::BadRequestMessage("Invalid Origin URL.".to_string()))?;

    Ok(host.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    #[test]
    fn test_get_request_domain_uses_origin() {
        let req = TestRequest::default()
            .insert_header(("Origin", "https://Example.COM:8443"))
            .insert_header(("Host", "other.example.com:8000"))
            .to_http_request();

        let domain = get_request_domain(&req).expect("Error getting domain.");
        assert_eq!(domain, "example.com");
    }

    #[test]
    fn test_get_request_domain_rejects_host_only() {
        let req = TestRequest::default()
            .insert_header(("Host", "localhost:8000"))
            .to_http_request();

        let err = get_request_domain(&req).expect_err("Expected error without Origin header.");
        assert!(matches!(
            err,
            Error::BadRequestMessage(ref msg) if msg == "Origin header is required to identify the instance."
        ));
    }

    #[test]
    fn test_get_request_domain_rejects_null_and_empty_origin() {
        for origin in ["null", "", "   "] {
            let req = TestRequest::default()
                .insert_header(("Origin", origin))
                .insert_header(("Host", "trees.example.org"))
                .to_http_request();

            let err = get_request_domain(&req).expect_err("Expected error for invalid Origin.");
            assert!(matches!(
                err,
                Error::BadRequestMessage(ref msg) if msg == "Origin header is required to identify the instance."
            ));
        }
    }

    #[test]
    fn test_get_request_domain_rejects_invalid_origin_url() {
        for origin in ["not-a-url", "mailto:user@example.com"] {
            let req = TestRequest::default()
                .insert_header(("Origin", origin))
                .to_http_request();

            let err = get_request_domain(&req).expect_err("Expected error for invalid Origin URL.");
            assert!(matches!(err, Error::BadRequestMessage(_)));
        }
    }

    #[test]
    fn test_get_request_domain_requires_origin() {
        let req = TestRequest::default().to_http_request();

        let err = get_request_domain(&req).expect_err("Expected error without headers.");
        assert!(matches!(
            err,
            Error::BadRequestMessage(ref msg) if msg == "Origin header is required to identify the instance."
        ));
    }
}
