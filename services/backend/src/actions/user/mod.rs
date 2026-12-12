//! This module groups public web actions related to users.

mod actions;
mod schemas;

pub use actions::*;
pub use schemas::UserRead;

use actix_web::web::ServiceConfig;

pub fn user_router(cfg: &mut ServiceConfig) {
    cfg.service(get_user_comments)
        .service(get_user_files)
        .service(get_user_heatmap)
        .service(get_user_history)
        .service(get_user);
}
