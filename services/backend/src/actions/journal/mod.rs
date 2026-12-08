mod actions;
mod schemas;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn journal_router(cfg: &mut ServiceConfig) {
    cfg.service(get_journal_action)
        .service(get_entity_history_action)
        .service(get_field_history_action);
}
