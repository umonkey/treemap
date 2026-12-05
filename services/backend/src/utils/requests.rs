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
    if let Some(header) = request.headers().get("origin") {
        let value = header
            .to_str()
            .map_err(|_| Error::BadRequestMessage("Invalid Origin header.".to_string()))?
            .trim();

        if !value.is_empty() && value != "null" {
            let url = Url::parse(value)
                .map_err(|_| Error::BadRequestMessage("Invalid Origin URL.".to_string()))?;

            if let Some(host) = url.host_str() {
                if !host.is_empty() {
                    return Ok(host.to_lowercase());
                }
            }
        }
    }

    let header = request
        .headers()
        .get("host")
        .ok_or_else(|| Error::BadRequestMessage("Missing Host header.".to_string()))?;

    let value = header
        .to_str()
        .map_err(|_| Error::BadRequestMessage("Invalid Host header.".to_string()))?
        .trim();

    let host = if value.starts_with('[') {
        if let Some(end) = value.find(']') {
            &value[..=end]
        } else {
            value
        }
    } else {
        value.split(':').next().unwrap_or(value)
    };

    if host.is_empty() {
        return Err(Error::BadRequestMessage("Invalid Host header.".to_string()));
    }

    Ok(host.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    #[test]
    fn test_get_request_domain_prefers_origin_over_host() {
        let req = TestRequest::default()
            .insert_header(("Origin", "https://Example.COM:8443"))
            .insert_header(("Host", "other.example.com:8000"))
            .to_http_request();

        let domain = get_request_domain(&req).expect("Error getting domain.");
        assert_eq!(domain, "example.com");
    }

    #[test]
    fn test_get_request_domain_falls_back_to_host_and_strips_port() {
        let req = TestRequest::default()
            .insert_header(("Host", "localhost:8000"))
            .to_http_request();

        let domain = get_request_domain(&req).expect("Error getting domain.");
        assert_eq!(domain, "localhost");
    }

    #[test]
    fn test_get_request_domain_ignores_null_origin() {
        let req = TestRequest::default()
            .insert_header(("Origin", "null"))
            .insert_header(("Host", "trees.example.org"))
            .to_http_request();

        let domain = get_request_domain(&req).expect("Error getting domain.");
        assert_eq!(domain, "trees.example.org");
    }

    #[test]
    fn test_get_request_domain_requires_origin_or_host() {
        let req = TestRequest::default().to_http_request();

        let err = get_request_domain(&req).expect_err("Expected error without headers.");
        assert!(matches!(err, Error::BadRequestMessage(_)));
    }
}
