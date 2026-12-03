mod actions;
mod schemas;
mod tag_actions;

pub use actions::*;
pub use schemas::{FileUploadResponse, TreeTagRead};
pub use tag_actions::*;

use actix_web::web::ServiceConfig;

pub fn tree_router(cfg: &mut ServiceConfig) {
    cfg.service(add_photos_action)
        .service(add_trees_action)
        .service(delete_tree_tag_action)
        .service(get_liked_trees_action)
        .service(get_new_trees_action)
        .service(get_tag_values_action)
        .service(get_tree_action)
        .service(get_tree_actors_action)
        .service(get_tree_defaults_action)
        .service(get_tree_history_action)
        .service(get_tree_observations_action)
        .service(add_tree_observation_action)
        .service(get_tree_stats_action)
        .service(get_tree_tags_action)
        .service(get_trees_action)
        .service(get_trees_json_action)
        .service(get_untagged_action)
        .service(search_trees_csv_action)
        .service(search_trees_json_action)
        .service(get_updated_trees_action)
        .service(like_tree_action)
        .service(move_tree_action)
        .service(replace_tree_action)
        .service(set_tree_tag_action)
        .service(unlike_tree_action)
        .service(update_tree_action)
        .service(update_tree_circumference_action)
        .service(update_tree_diameter_action)
        .service(update_tree_height_action)
        .service(update_tree_location_action)
        .service(update_tree_partial_action)
        .service(update_tree_state_action)
        .service(update_tree_thumbnail_action);
}
