use crate::infra::database::{Attributes, Value};
use crate::types::{Error, Result};
use serde::Serialize;

/// The entity a like can be attached to.
///
/// Trees, users, water sources, and alerts can be liked; the database column
/// stays open text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LikeEntity {
    Tree,
    User,
    Water,
    Alert,
}

impl LikeEntity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::User => "user",
            Self::Water => "water",
            Self::Alert => "alert",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.to_lowercase().as_str() {
            "tree" => Some(Self::Tree),
            "user" => Some(Self::User),
            "water" => Some(Self::Water),
            "alert" => Some(Self::Alert),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Like {
    pub entity_type: LikeEntity,
    pub entity_id: u64,
    pub user_id: u64,
    pub state: bool,
    pub updated_at: u64,
}

impl Like {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        let raw = attributes.require_string("entity_type")?;

        let entity_type = LikeEntity::parse(&raw)
            .ok_or_else(|| Error::DatabaseStructure(format!("Unknown like entity_type: {raw}")))?;

        Ok(Self {
            entity_type,
            entity_id: attributes.require_u64("entity_id")?,
            user_id: attributes.require_u64("user_id")?,
            state: attributes.require_i64("state")? != 0,
            updated_at: attributes.require_u64("updated_at")?,
        })
    }

    pub fn to_attributes(&self) -> Attributes {
        Attributes::from(&[
            (
                "entity_type".to_string(),
                Value::from(self.entity_type.as_str()),
            ),
            ("entity_id".to_string(), Value::from(self.entity_id as i64)),
            ("user_id".to_string(), Value::from(self.user_id as i64)),
            (
                "state".to_string(),
                Value::from(if self.state { 1 } else { 0 }),
            ),
            (
                "updated_at".to_string(),
                Value::from(self.updated_at as i64),
            ),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_known_entity_type() {
        assert_eq!(Some(LikeEntity::Tree), LikeEntity::parse("tree"));
        assert_eq!(Some(LikeEntity::Tree), LikeEntity::parse("TREE"));
        assert_eq!(Some(LikeEntity::User), LikeEntity::parse("user"));
        assert_eq!(Some(LikeEntity::User), LikeEntity::parse("USER"));
        assert_eq!(Some(LikeEntity::Water), LikeEntity::parse("water"));
        assert_eq!(Some(LikeEntity::Water), LikeEntity::parse("WATER"));
        assert_eq!(Some(LikeEntity::Alert), LikeEntity::parse("alert"));
        assert_eq!(Some(LikeEntity::Alert), LikeEntity::parse("ALERT"));
    }

    #[test]
    fn test_parse_unknown_entity_type() {
        assert_eq!(None, LikeEntity::parse("comment"));
        assert_eq!(None, LikeEntity::parse(""));
    }

    #[test]
    fn test_like_attributes_roundtrip() {
        let like = Like {
            entity_type: LikeEntity::User,
            entity_id: 42,
            user_id: 7,
            state: true,
            updated_at: 123456,
        };

        let attrs = like.to_attributes();
        let parsed = Like::from_attributes(&attrs).expect("Error parsing Like attributes.");

        assert_eq!(parsed.entity_type, LikeEntity::User);
        assert_eq!(parsed.entity_id, 42);
        assert_eq!(parsed.user_id, 7);
        assert!(parsed.state);
        assert_eq!(parsed.updated_at, 123456);
    }
}
