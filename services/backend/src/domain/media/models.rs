//! Polymorphic link rows between domain entities and files.

use crate::infra::database::Attributes;
use crate::types::{Error, Result};
use serde::Serialize;

/// The entity a media file can be attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaEntity {
    Tree,
    Water,
    Alert,
}

impl MediaEntity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Water => "water",
            Self::Alert => "alert",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.to_lowercase().as_str() {
            "tree" => Some(Self::Tree),
            "water" => Some(Self::Water),
            "alert" => Some(Self::Alert),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Media {
    pub id: u64,
    pub entity_type: MediaEntity,
    pub entity_id: u64,
    pub file_id: u64,
    pub sort_order: u64,
    pub added_at: u64,
    pub added_by: u64,
    pub deleted_at: Option<u64>,
    pub deleted_by: Option<u64>,
}

impl Media {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        let raw = attributes.require_string("entity_type")?;

        let entity_type = MediaEntity::parse(&raw)
            .ok_or_else(|| Error::DatabaseStructure(format!("Unknown media entity_type: {raw}")))?;

        Ok(Self {
            id: attributes.require_u64("id")?,
            entity_type,
            entity_id: attributes.require_u64("entity_id")?,
            file_id: attributes.require_u64("file_id")?,
            sort_order: attributes.get_u64("sort_order")?.unwrap_or(0),
            added_at: attributes.require_u64("added_at")?,
            added_by: attributes.require_u64("added_by")?,
            deleted_at: attributes.get_u64("deleted_at")?,
            deleted_by: attributes.get_u64("deleted_by")?,
        })
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::database::Value;

    #[test]
    fn test_parse_known_entity_type() {
        assert_eq!(Some(MediaEntity::Tree), MediaEntity::parse("tree"));
        assert_eq!(Some(MediaEntity::Tree), MediaEntity::parse("TREE"));
        assert_eq!(Some(MediaEntity::Water), MediaEntity::parse("water"));
        assert_eq!(Some(MediaEntity::Water), MediaEntity::parse("WATER"));
        assert_eq!(Some(MediaEntity::Alert), MediaEntity::parse("alert"));
        assert_eq!(Some(MediaEntity::Alert), MediaEntity::parse("ALERT"));
    }

    #[test]
    fn test_parse_unknown_entity_type() {
        assert_eq!(None, MediaEntity::parse("vehicle"));
    }

    #[test]
    fn test_as_str() {
        assert_eq!("tree", MediaEntity::Tree.as_str());
        assert_eq!("water", MediaEntity::Water.as_str());
        assert_eq!("alert", MediaEntity::Alert.as_str());
    }

    #[test]
    fn test_from_attributes_rejects_unknown_entity_type() {
        let attributes = Attributes::from(&[
            ("id".to_string(), Value::from(1)),
            ("entity_type".to_string(), Value::from("vehicle")),
            ("entity_id".to_string(), Value::from(10)),
            ("file_id".to_string(), Value::from(20)),
            ("sort_order".to_string(), Value::from(0)),
            ("added_at".to_string(), Value::from(100)),
            ("added_by".to_string(), Value::from(1)),
        ]);

        let result = Media::from_attributes(&attributes);

        assert!(matches!(result, Err(Error::DatabaseStructure(_))));
    }
}
