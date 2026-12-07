mod actions;
pub mod schemas;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn transcribe_router(cfg: &mut ServiceConfig) {
    cfg.service(transcribe_action);
}
