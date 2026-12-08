mod actions;
mod schemas;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn photo_router(cfg: &mut ServiceConfig) {
    cfg.service(list_photos_action).service(add_photos_action);
}
