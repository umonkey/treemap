//! This handles the tree page request by preparing some HTML metadata
//! and injecting it into the default index.html file.

use crate::domain::tree::TreeService;
use crate::services::app::CurrentInstance;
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
    instance: CurrentInstance,
    tree_service: Injected<TreeService>,
    meta_service: Injected<MetaService>,
    path: Path<PathInfo>,
) -> Result<HttpResponse> {
    serve_tree_meta(req.path(), &instance, tree_service, meta_service, path.id).await
}

#[get("/{id:\\d+}/preview")]
pub async fn tree_preview_action(
    req: HttpRequest,
    instance: CurrentInstance,
    tree_service: Injected<TreeService>,
    meta_service: Injected<MetaService>,
    path: Path<PathInfo>,
) -> Result<HttpResponse> {
    serve_tree_meta(req.path(), &instance, tree_service, meta_service, path.id).await
}

async fn serve_tree_meta(
    path: &str,
    instance: &CurrentInstance,
    tree_service: Injected<TreeService>,
    meta_service: Injected<MetaService>,
    id: u64,
) -> Result<HttpResponse> {
    if instance.is_private {
        let body = fs::read_to_string("static/index.html").await.map_err(|e| {
            error!("Error reading file: {e:?}");
            Error::FileNotFound
        })?;

        let html = meta_service.inject_robots(&body, path);
        let cache_control = CacheControl(vec![
            CacheDirective::NoCache,
            CacheDirective::MustRevalidate,
        ]);

        return Ok(HttpResponse::Ok()
            .content_type("text/html")
            .insert_header(cache_control)
            .body(html));
    }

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
