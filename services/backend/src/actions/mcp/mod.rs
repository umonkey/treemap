pub mod actions;
pub mod schemas;
pub mod tokens;

pub use actions::*;
pub use tokens::*;

use actix_web::web;

pub fn mcp_router(cfg: &mut web::ServiceConfig) {
    cfg.service(mcp_handler);
    cfg.service(mcp_get_not_allowed);
    cfg.service(mcp_delete_not_allowed);
    cfg.service(mcp_root_not_found);
    cfg.service(mcp_root_get_not_allowed);
    cfg.service(mcp_root_delete_not_allowed);
}

pub fn mcp_api_router(cfg: &mut web::ServiceConfig) {
    cfg.service(list_mcp_tokens_action);
    cfg.service(create_mcp_token_action);
    cfg.service(delete_mcp_token_action);
}
