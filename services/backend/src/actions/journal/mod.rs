mod actions;
mod schemas;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn journal_router(cfg: &mut ServiceConfig) {
    cfg.service(get_journal_action);
}
