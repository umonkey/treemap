//! This handles the tree page request by preparing some HTML metadata
//! and injecting it into the default index.html file.

use crate::domain::instance::InstanceService;
use crate::domain::tree::TreeService;
use crate::services::meta::MetaService;
use crate::services::Injected;
use crate::types::*;
use actix_web::http::header::{CacheControl, CacheDirective, Expires};
use actix_web::web::Path;
use actix_web::{get, HttpRequest, HttpResponse};
use log::error;
use serde::Deserialize;
use std::time::{Duration, SystemTime};
use tokio::fs;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[get("/{id:\\d+}")]
pub async fn tree_page_action(
    req: HttpRequest,
    instance_service: Injected<InstanceService>,
    tree_service: Injected<TreeService>,
    meta_service: Injected<MetaService>,
    path: Path<PathInfo>,
) -> Result<HttpResponse> {
    serve_tree_meta(&req, instance_service, tree_service, meta_service, path.id).await
}

#[get("/{id:\\d+}/preview")]
pub async fn tree_preview_action(
    req: HttpRequest,
    instance_service: Injected<InstanceService>,
    tree_service: Injected<TreeService>,
    meta_service: Injected<MetaService>,
    path: Path<PathInfo>,
) -> Result<HttpResponse> {
    serve_tree_meta(&req, instance_service, tree_service, meta_service, path.id).await
}

fn extract_host_domain(req: &HttpRequest) -> Option<String> {
    let conn = req.connection_info();
    let host = conn.host().trim();

    if host.is_empty() {
        return None;
    }

    let domain = if let Some(rest) = host.strip_prefix('[') {
        rest.split(']').next().unwrap_or(rest)
    } else {
        host.split(':').next().unwrap_or(host)
    };

    let domain = domain.trim().to_lowercase();

    if domain.is_empty() {
        None
    } else {
        Some(domain)
    }
}

async fn serve_index_html(path: &str, meta_service: &MetaService) -> Result<HttpResponse> {
    let body = fs::read_to_string("static/index.html").await.map_err(|e| {
        error!("Error reading file: {e:?}");
        Error::FileNotFound
    })?;

    let html = meta_service.inject_robots(&body, path);

    let cache_control = CacheControl(vec![
        CacheDirective::NoCache,
        CacheDirective::MustRevalidate,
    ]);

    Ok(HttpResponse::Ok()
        .content_type("text/html")
        .insert_header(cache_control)
        .body(html))
}

async fn serve_tree_meta(
    req: &HttpRequest,
    instance_service: Injected<InstanceService>,
    tree_service: Injected<TreeService>,
    meta_service: Injected<MetaService>,
    id: u64,
) -> Result<HttpResponse> {
    let path = req.path();

    let Some(domain) = extract_host_domain(req) else {
        return serve_index_html(path, &meta_service).await;
    };

    let instance = match instance_service.validate_instance(&domain).await {
        Ok(instance) if !instance.is_private => instance,
        Ok(_) | Err(Error::InstanceNotFound | Error::InstanceDisabled) => {
            return serve_index_html(path, &meta_service).await;
        }
        Err(e) => return Err(e),
    };

    let tree = tree_service.get_tree_for_instance(id, instance.id).await?;

    let html = meta_service.get_tree(&tree, &instance.domain).await?;
    let html = meta_service.inject_robots(&html, path);

    let cache_control = CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(60)]);

    let expiration = SystemTime::now() + Duration::from_secs(60);
    let expiration_header = Expires(expiration.into());

    let res = HttpResponse::Ok()
        .content_type("text/html")
        .insert_header(cache_control)
        .insert_header(expiration_header)
        .body(html);

    Ok(res)
}

#[cfg(test)]
mod tests {
    use crate::actions::meta::meta_router;
    use crate::domain::tree::{Tree, TreeRepository};
    use crate::services::{AppState, ContextExt};
    use actix_web::http::StatusCode;
    use actix_web::test;
    use actix_web::web;
    use actix_web::App;
    use std::sync::Arc;

    async fn setup() -> Arc<AppState> {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled, is_private) VALUES \
                 (9101, 'public-meta.treemaps.app', 'Public Meta', 'pub@treemaps.app', 1, 0), \
                 (9102, 'private-meta.treemaps.app', 'Private Meta', 'priv@treemaps.app', 1, 1)",
                &[],
            )
            .await
            .expect("Error creating test instances.");

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository.");

        trees
            .add(&Tree {
                id: 91001,
                instance_id: 9101,
                species: "Quercus robur".to_string(),
                ..Default::default()
            })
            .await
            .expect("Error adding public tree.");

        trees
            .add(&Tree {
                id: 91002,
                instance_id: 9102,
                species: "Pinus sylvestris".to_string(),
                ..Default::default()
            })
            .await
            .expect("Error adding private tree.");

        state
    }

    #[actix_web::test]
    async fn test_tree_page_public_host_without_origin() {
        let state = setup().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/tree").configure(meta_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/tree/91001")
            .insert_header(("Host", "Public-Meta.treemaps.app:8443"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body = test::read_body(resp).await;
        let html = std::str::from_utf8(&body).expect("Response should be UTF-8");

        assert!(html.contains("Quercus robur"));
        assert!(html.contains("public-meta.treemaps.app/tree/91001"));
        assert!(html.contains("<meta name=\"robots\" content=\"noindex\">"));
    }

    #[actix_web::test]
    async fn test_tree_page_unknown_host_without_origin() {
        let state = setup().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/tree").configure(meta_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/tree/91001")
            .insert_header(("Host", "unknown-meta.treemaps.app"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body = test::read_body(resp).await;
        let html = std::str::from_utf8(&body).expect("Response should be UTF-8");

        assert!(html.contains("<h1>It Works!</h1>"));
        assert!(html.contains("<meta name=\"robots\" content=\"noindex\">"));
        assert!(!html.contains("Quercus robur"));
    }

    #[actix_web::test]
    async fn test_tree_page_private_host_falls_back_to_index() {
        let state = setup().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/tree").configure(meta_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/tree/91002")
            .insert_header(("Host", "private-meta.treemaps.app:8080"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body = test::read_body(resp).await;
        let html = std::str::from_utf8(&body).expect("Response should be UTF-8");

        assert!(html.contains("<h1>It Works!</h1>"));
        assert!(html.contains("<meta name=\"robots\" content=\"noindex\">"));
        assert!(!html.contains("Pinus sylvestris"));
    }

    #[actix_web::test]
    async fn test_tree_preview_public_host_without_origin() {
        let state = setup().await;

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/tree").configure(meta_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/tree/91001/preview")
            .insert_header(("Host", "public-meta.treemaps.app"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body = test::read_body(resp).await;
        let html = std::str::from_utf8(&body).expect("Response should be UTF-8");

        assert!(html.contains("Quercus robur"));
        assert!(html.contains("<meta name=\"robots\" content=\"noindex\">"));
    }
}
