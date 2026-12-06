//! Database models for voice recordings.

use crate::infra::database::{Attributes, Value};
#[cfg(test)]
use crate::types::{Error, Result};

/// The entity a recording applies to.
///
/// Only trees are supported today. A future surface adds a variant here and a
/// matching arm in the recording service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingEntity {
    Tree,
}

impl RecordingEntity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tree => "tree",
        }
    }

    /// Parse a stored or requested entity type.
    ///
    /// Unlike `FileKind::from_str`, an unknown value is not mapped to a
    /// default: it must stay distinguishable from a valid type.
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_lowercase().as_str() {
            "tree" => Some(Self::Tree),
            _ => None,
        }
    }
}

/// A single recorded voice note for a tree.
#[derive(Clone, Debug, Default)]
pub struct Recording {
    pub id: u64,
    pub instance_id: u64,
    pub user_id: u64,
    pub entity_type: String,
    pub entity_id: u64,
    pub added_at: u64,
    pub processed_at: Option<u64>,
    pub text: Option<String>,
    pub file_path: Option<String>,
}

impl Recording {
    #[cfg(test)]
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        let raw_entity_type = attributes.require_string("entity_type")?;

        RecordingEntity::parse(&raw_entity_type).ok_or_else(|| {
            Error::DatabaseStructure(format!("Unknown recording entity_type: {raw_entity_type}"))
        })?;

        Ok(Self {
            id: attributes.require_u64("id")?,
            instance_id: attributes.require_u64("instance_id")?,
            user_id: attributes.require_u64("user_id")?,
            entity_type: raw_entity_type,
            entity_id: attributes.require_u64("entity_id")?,
            added_at: attributes.require_u64("added_at")?,
            processed_at: attributes.get_u64("processed_at")?,
            text: attributes.get_string("text")?,
            file_path: attributes.get_string("file_path")?,
        })
    }

    pub fn to_attributes(&self) -> Attributes {
        Attributes::from(&[
            ("id".to_string(), Value::from(self.id as i64)),
            (
                "instance_id".to_string(),
                Value::from(self.instance_id as i64),
            ),
            ("user_id".to_string(), Value::from(self.user_id as i64)),
            (
                "entity_type".to_string(),
                Value::from(self.entity_type.clone()),
            ),
            ("entity_id".to_string(), Value::from(self.entity_id as i64)),
            ("added_at".to_string(), Value::from(self.added_at as i64)),
            (
                "processed_at".to_string(),
                Value::from(self.processed_at.map(|value| value as i64)),
            ),
            ("text".to_string(), Value::from(self.text.clone())),
            ("file_path".to_string(), Value::from(self.file_path.clone())),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_known_entity_type() {
        assert_eq!(Some(RecordingEntity::Tree), RecordingEntity::parse("tree"));
        assert_eq!(Some(RecordingEntity::Tree), RecordingEntity::parse("TREE"));
        assert_eq!(None, RecordingEntity::parse("water"));
    }

    #[test]
    fn test_as_str() {
        assert_eq!("tree", RecordingEntity::Tree.as_str());
    }

    #[test]
    fn test_attributes_roundtrip() {
        let recording = Recording {
            id: 1,
            instance_id: 2,
            user_id: 3,
            entity_type: "tree".to_string(),
            entity_id: 4,
            added_at: 5,
            processed_at: Some(6),
            text: Some("Taller tree".to_string()),
            file_path: None,
        };

        let parsed = Recording::from_attributes(&recording.to_attributes())
            .expect("recording attributes must round-trip");

        assert_eq!(parsed.id, 1);
        assert_eq!(parsed.entity_type, "tree");
        assert_eq!(parsed.processed_at, Some(6));
        assert_eq!(parsed.text.as_deref(), Some("Taller tree"));
        assert_eq!(parsed.file_path, None);
    }

    #[test]
    fn test_from_attributes_rejects_unknown_entity_type() {
        let attributes = Attributes::from(&[
            ("id".to_string(), Value::from(1)),
            ("instance_id".to_string(), Value::from(1)),
            ("user_id".to_string(), Value::from(1)),
            ("entity_type".to_string(), Value::from("water")),
            ("entity_id".to_string(), Value::from(1)),
            ("added_at".to_string(), Value::from(0)),
        ]);

        let result = Recording::from_attributes(&attributes);

        assert!(matches!(result, Err(Error::DatabaseStructure(_))));
    }
}
