//! A single tag attached to a tree.

use crate::infra::database::Attributes;
use crate::types::Result;

/// The maximum number of tags a single tree may carry.
pub const MAX_TAGS_PER_TREE: usize = 32;

#[derive(Clone, Debug, Default)]
pub struct TreeTag {
    pub tree_id: u64,
    pub key: String,
    pub value: String,
    pub added_at: u64,
    pub added_by: u64,
}

impl TreeTag {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            tree_id: attributes.require_u64("tree_id")?,
            key: attributes.require_string("key")?,
            value: attributes.require_string("value")?,
            added_at: attributes.require_u64("added_at")?,
            added_by: attributes.require_u64("added_by")?,
        })
    }
}
