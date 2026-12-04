mod actions;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn like_router(cfg: &mut ServiceConfig) {
    cfg.service(check_like_action)
        .service(add_like_action)
        .service(remove_like_action);
}
