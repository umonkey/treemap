pub mod actions;
pub mod schemas;

pub use actions::*;

use actix_web::web;

pub fn oauth_well_known_router(cfg: &mut web::ServiceConfig) {
    cfg.service(protected_resource_metadata_action);
    cfg.service(authorization_server_metadata_action);
}

pub fn oauth_router(cfg: &mut web::ServiceConfig) {
    cfg.service(register_client_action);
    cfg.service(token_action);
}

pub fn oauth_api_router(cfg: &mut web::ServiceConfig) {
    cfg.service(approve_oauth_action);
}
