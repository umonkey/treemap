//! This is the backend server.
//!
//! It first handles the API routes, then the static files,
//! then the default action which is to serve the index file.

use crate::actions::alert::alert_router;
use crate::actions::comment::comment_router;
use crate::actions::default::default_action;
use crate::actions::duplicate::duplicate_router;
use crate::actions::export::export_router;
use crate::actions::file::file_router;
use crate::actions::health::health_router;
use crate::actions::heatmap::heatmap_router;
use crate::actions::instance::instance_router;
use crate::actions::journal::journal_router;
use crate::actions::like::like_router;
use crate::actions::login::login_router;

use crate::actions::mcp::mcp_router;
use crate::actions::me::me_router;
use crate::actions::meta::meta_router;
use crate::actions::oauth::{oauth_api_router, oauth_router, oauth_well_known_router};
use crate::actions::panorama::{get_panoramas_geo_json_action, panorama_router};
use crate::actions::settings::settings_router;
use crate::actions::species::species_router;
use crate::actions::stats::stats_router;
use crate::actions::street::street_router;
use crate::actions::transcription::transcribe_router;
use crate::actions::tree::{get_trees_json_action, tree_router};
use crate::actions::upload::upload_router;
use crate::actions::user::user_router;
use crate::actions::water::{get_water_json_action, water_router};
use crate::infra::secrets::{get_secret_or, get_secret_parsed, EnvVar};
use crate::services::*;
use crate::types::Result;
use actix_cors::Cors;
use actix_files::{Files, NamedFile};
use actix_web::{
    get, middleware::DefaultHeaders, web, web::PayloadConfig, App, HttpResponse, HttpServer,
};
use log::{debug, info};
use std::sync::Arc;
use std::time::Duration;

#[get("/manifest.json")]
async fn manifest_action() -> actix_web::Result<NamedFile> {
    Ok(NamedFile::open("./static/manifest.json")?.set_content_type(
        "application/manifest+json"
            .parse()
            .expect("manifest content type must be a valid MIME type"),
    ))
}

#[get("/.well-known/assetlinks.json")]
async fn assetlinks_action() -> actix_web::Result<NamedFile> {
    Ok(
        NamedFile::open("./static/.well-known/assetlinks.json")?.set_content_type(
            "application/json"
                .parse()
                .expect("assetlinks content type must be a valid MIME type"),
        ),
    )
}

pub async fn serve_command() -> Result<()> {
    let state = Arc::new(AppState::new().await?);

    let workers = get_secret_parsed(EnvVar::Workers, 1)?;
    let host_addr = get_secret_or(EnvVar::ServerAddr, "0.0.0.0");
    let host_port: u16 = get_secret_parsed(EnvVar::ServerPort, 8000)?;
    let payload_size = get_secret_parsed(EnvVar::PayloadSize, 50_485_760)?;

    info!(
        "Running {} worker(s) at {}:{}.",
        workers, host_addr, host_port
    );

    HttpServer::new(move || {
        debug!("Initializing new thread.");

        App::new()
            .wrap(
                Cors::default()
                    .allow_any_origin()
                    .allowed_methods(vec!["HEAD", "GET", "POST", "PUT", "PATCH", "DELETE"])
                    .allow_any_header()
                    .max_age(3600),
            )
            .app_data(web::Data::from(state.clone()))
            .app_data(PayloadConfig::new(payload_size))
            .wrap(RequestMetrics)
            // Prioritize because of collisions with wildcards later.
            .service(
                web::scope("/health")
                    .default_service(web::to(|| async { HttpResponse::NotFound().finish() }))
                    .configure(health_router),
            )
            .service(
                web::scope("/mcp")
                    .wrap(Transaction)
                    .wrap(sentry_actix::Sentry::with_transaction())
                    .configure(mcp_router),
            )
            .service(
                web::scope("/oauth")
                    .wrap(DefaultHeaders::new().add(("Cache-Control", "no-store")))
                    .wrap(Transaction)
                    .wrap(sentry_actix::Sentry::with_transaction())
                    .configure(oauth_router),
            )
            .configure(oauth_well_known_router)
            .service(
                web::scope("/tree")
                    .wrap(Transaction)
                    .wrap(sentry_actix::Sentry::with_transaction())
                    .configure(meta_router),
            )
            .service(
                web::scope("/_app/immutable")
                    .wrap(
                        DefaultHeaders::new()
                            .add(("Cache-Control", "public, max-age=31536000, immutable")),
                    )
                    .default_service(
                        Files::new("", "./static/_app/immutable")
                            .prefer_utf8(true)
                            .default_handler(web::to(|| async {
                                HttpResponse::NotFound().finish()
                            })),
                    ),
            )
            .service(
                web::scope("/_app")
                    // Serves `_app/version.json`, which SvelteKit polls for update detection, so
                    // it must never be served from a stale cache.
                    .wrap(DefaultHeaders::new().add(("Cache-Control", "no-cache")))
                    .default_service(
                        Files::new("", "./static/_app")
                            .prefer_utf8(true)
                            .default_handler(web::to(|| async {
                                HttpResponse::NotFound().finish()
                            })),
                    ),
            )
            // Voice transcription is registered before `/api` and without the
            // `Transaction` middleware: the handler opens its own short
            // transaction for the apply so the write lock is not held across
            // the OpenRouter calls.
            .service(
                web::scope("/api/transcribe")
                    .wrap(DefaultHeaders::new().add(("Cache-Control", "no-store")))
                    .wrap(sentry_actix::Sentry::with_transaction())
                    .configure(transcribe_router),
            )
            .service(
                web::scope("/api")
                    .wrap(DefaultHeaders::new().add(("Cache-Control", "no-store")))
                    .wrap(Transaction)
                    .wrap(sentry_actix::Sentry::with_transaction())
                    .configure(configure_api),
            )
            .service(manifest_action)
            .service(assetlinks_action)
            // The shell at "/" must always be revalidated, otherwise a client can boot a stale
            // asset graph after a deploy and fail to load chunks that no longer exist. Route it
            // through the same handler as the SPA fallback, which sets the caching headers.
            .service(web::resource("/").to(default_action))
            .service(
                // Dotfiles under "static" are intentionally not served; each one needs an
                // explicit route, such as the "/.well-known/assetlinks.json" handler above.
                Files::new("/", "./static")
                    .prefer_utf8(true)
                    .index_file("index.html"),
            )
            .default_service(actix_web::web::to(default_action))
    })
    .bind((host_addr.as_str(), host_port))?
    .workers(workers)
    .keep_alive(Duration::from_secs(60))
    .run()
    .await?;

    Ok(())
}

fn configure_api(cfg: &mut web::ServiceConfig) {
    cfg.service(get_panoramas_geo_json_action)
        .service(get_trees_json_action)
        .service(get_water_json_action)
        .service(web::scope("/panoramas").configure(panorama_router))
        .service(web::scope("/export").configure(export_router))
        .service(web::scope("/settings").configure(settings_router))
        .service(web::scope("/instance").configure(instance_router))
        .service(web::scope("/comments").configure(comment_router))
        .service(web::scope("/likes").configure(like_router))
        .service(web::scope("/journal").configure(journal_router))
        .service(web::scope("/upload").configure(upload_router))
        .service(web::scope("/duplicates").configure(duplicate_router))
        .service(web::scope("/files").configure(file_router))
        .service(web::scope("/heatmap").configure(heatmap_router))
        .service(web::scope("/alerts").configure(alert_router))
        .service(web::scope("/me").configure(me_router))
        .service(web::scope("/species").configure(species_router))
        .service(web::scope("/stats").configure(stats_router))
        .service(web::scope("/streets").configure(street_router))
        .service(web::scope("/trees").configure(tree_router))
        .service(web::scope("/water").configure(water_router))
        .service(web::scope("/users").configure(user_router))
        .service(web::scope("/login").configure(login_router))
        .service(web::scope("/oauth").configure(oauth_api_router));
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::http::StatusCode;
    use actix_web::test;

    #[actix_web::test]
    async fn test_geojson_routes_match_expected_handlers() {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));

        state
            .database()
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled) VALUES (1, 'example.com', 'Example', 'test@example.com', 1)",
                &[],
            )
            .await
            .expect("Error seeding test instance.");

        state
            .database()
            .execute_sql(
                "INSERT OR REPLACE INTO panoramas (id, instance_id, storage_key, created_at, created_by, status, title) VALUES (123, 1, '123', 0, 1, 'SUCCESS', 'Test')",
                &[],
            )
            .await
            .expect("Error seeding test panorama.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api").configure(configure_api)),
        )
        .await;

        let ok_routes = [
            "/api/panoramas.geojson?n=0&e=0&s=0&w=0&points=false&lines=false",
            "/api/panoramas/hints.geojson?n=0&e=0&s=0&w=0",
            "/api/panoramas/123/hints.geojson",
            "/api/trees.geojson?n=1&e=1&s=0&w=0&zoom=10",
            "/api/trees/search.geojson?n=1&e=1&s=0&w=0",
            "/api/water.geojson?n=1&e=1&s=0&w=0",
            "/api/alerts/active.geojson",
        ];

        for uri in ok_routes {
            let req = test::TestRequest::get()
                .uri(uri)
                .insert_header(("Origin", "https://example.com"))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::OK, "expected 200 for {uri}");
        }

        // `/{id}.geojson` must match `get_panorama_geo_json_action` (public, returns 404
        // for missing panorama) rather than `get_panorama_action` (`/{id}`, requires
        // `PanoEdit` and returns 401 when unauthenticated).
        let geo_req = test::TestRequest::get()
            .uri("/api/panoramas/123.geojson")
            .insert_header(("Origin", "https://example.com"))
            .to_request();
        let geo_resp = test::call_service(&app, geo_req).await;
        assert_ne!(
            geo_resp.status(),
            StatusCode::UNAUTHORIZED,
            "/{{id}}.geojson must not be shadowed by /{{id}}"
        );

        let pano_req = test::TestRequest::get()
            .uri("/api/panoramas/123")
            .insert_header(("Origin", "https://example.com"))
            .to_request();
        let pano_resp = test::call_service(&app, pano_req).await;
        assert_eq!(pano_resp.status(), StatusCode::UNAUTHORIZED);

        let removed_routes = [
            "/api/panoramas/123/geo.json",
            "/api/panoramas/123/hints.json",
            "/api/trees/geo.json",
            "/api/trees/search.json",
            "/api/water/geo.json",
            "/api/alerts/active",
        ];

        for uri in removed_routes {
            let req = test::TestRequest::get().uri(uri).to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(
                resp.status(),
                StatusCode::NOT_FOUND,
                "expected 404 for removed route {uri}"
            );
        }
    }

    #[actix_web::test]
    async fn test_settings_routes_reachable() {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));

        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api").configure(configure_api)),
        )
        .await;

        let get_req = test::TestRequest::get().uri("/api/settings").to_request();
        let get_resp = test::call_service(&app, get_req).await;
        assert_ne!(get_resp.status(), StatusCode::NOT_FOUND);
        assert_ne!(get_resp.status(), StatusCode::METHOD_NOT_ALLOWED);

        let patch_req = test::TestRequest::patch().uri("/api/settings").to_request();
        let patch_resp = test::call_service(&app, patch_req).await;
        assert_eq!(patch_resp.status(), StatusCode::UNAUTHORIZED);
    }
}
