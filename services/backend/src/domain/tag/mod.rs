//! Free-form key/value tags attached to trees.

mod models;
mod repository;
mod service;

pub use models::{TreeTag, MAX_TAGS_PER_TREE};
pub use repository::TagRepository;
pub use service::TreeTagService;
