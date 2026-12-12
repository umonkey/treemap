//! This module groups administrative web actions related to user management.

mod actions;
mod schemas;

pub use actions::*;

use actix_web::web::ServiceConfig;

pub fn user_admin_router(cfg: &mut ServiceConfig) {
    cfg.service(get_admin_users)
        .service(create_admin_user)
        .service(get_admin_user)
        .service(update_admin_user);
}
