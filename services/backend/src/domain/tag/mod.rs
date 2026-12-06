//! Free-form key/value tags attached to entities.

mod models;
mod repository;
mod service;

pub use models::{Tag, ENTITY_TYPE_TREE, MAX_TAGS_PER_TREE};
pub use repository::TagRepository;
pub use service::TreeTagService;
