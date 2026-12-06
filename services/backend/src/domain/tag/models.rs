//! A single tag attached to an entity.

use crate::infra::database::Attributes;
use crate::types::Result;

/// The entity type string for trees in the `tags` table.
pub const ENTITY_TYPE_TREE: &str = "tree";

/// The maximum number of tags a single tree may carry.
pub const MAX_TAGS_PER_TREE: usize = 32;

#[derive(Clone, Debug, Default)]
pub struct Tag {
    pub entity_type: String,
    pub entity_id: u64,
    pub instance_id: u64,
    pub key: String,
    pub value: String,
    pub added_at: u64,
    pub added_by: u64,
}

impl Tag {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            entity_type: attributes.require_string("entity_type")?,
            entity_id: attributes.require_u64("entity_id")?,
            instance_id: attributes.require_u64("instance_id")?,
            key: attributes.require_string("key")?,
            value: attributes.require_string("value")?,
            added_at: attributes.require_u64("added_at")?,
            added_by: attributes.require_u64("added_by")?,
        })
    }
}
