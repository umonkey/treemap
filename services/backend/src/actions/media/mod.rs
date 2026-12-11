mod actions;
mod schemas;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn media_router(cfg: &mut ServiceConfig) {
    cfg.service(list_recent_photos_action)
        .service(list_media_action)
        .service(add_media_action);
}
