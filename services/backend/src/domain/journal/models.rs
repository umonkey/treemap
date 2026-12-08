use crate::infra::database::Attributes;
use crate::types::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityKind {
    Tree,
    WaterSource,
    Panorama,
    User,
    Alert,
}

impl EntityKind {
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Tree, "tree"),
        (Self::WaterSource, "water_source"),
        (Self::Panorama, "panorama"),
        (Self::User, "user"),
        (Self::Alert, "alert"),
    ];

    pub fn as_str(&self) -> &'static str {
        let name = match self {
            Self::Tree => "tree",
            Self::WaterSource => "water_source",
            Self::Panorama => "panorama",
            Self::User => "user",
            Self::Alert => "alert",
        };

        // The exhaustive match forces a new variant to be named here; the
        // table above is the list callers iterate, so keep the two in step.
        debug_assert!(Self::ALL.contains(&(*self, name)));

        name
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, candidate)| *candidate == name)
            .map(|(kind, _)| *kind)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Created,
    Updated,
    Confirmed,
    Merged,
    Replaced,
    Removed,
    Imported,
}

impl Action {
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::Created, "created"),
        (Self::Updated, "updated"),
        (Self::Confirmed, "confirmed"),
        (Self::Merged, "merged"),
        (Self::Replaced, "replaced"),
        (Self::Removed, "removed"),
        (Self::Imported, "imported"),
    ];

    pub fn as_str(&self) -> &'static str {
        let name = match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Confirmed => "confirmed",
            Self::Merged => "merged",
            Self::Replaced => "replaced",
            Self::Removed => "removed",
            Self::Imported => "imported",
        };

        // The exhaustive match forces a new variant to be named here; the
        // table above is the list callers iterate, so keep the two in step.
        debug_assert!(Self::ALL.contains(&(*self, name)));

        name
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, candidate)| *candidate == name)
            .map(|(action, _)| *action)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Web,
    Cli,
    Mcp,
    System,
}

impl Source {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Cli => "cli",
            Self::Mcp => "mcp",
            Self::System => "system",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "web" => Some(Self::Web),
            "cli" => Some(Self::Cli),
            "mcp" => Some(Self::Mcp),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Change {
    pub field: String,
    pub old: Option<serde_json::Value>,
    pub new: Option<serde_json::Value>,
}

impl Change {
    pub fn new(
        field: impl Into<String>,
        old: Option<serde_json::Value>,
        new: Option<serde_json::Value>,
    ) -> Self {
        Self {
            field: field.into(),
            old,
            new,
        }
    }

    pub fn text(field: impl Into<String>, old: Option<&str>, new: &str) -> Self {
        Self::new(
            field,
            old.map(|value| serde_json::Value::String(value.to_string())),
            Some(serde_json::Value::String(new.to_string())),
        )
    }

    pub fn number(field: impl Into<String>, old: Option<f64>, new: f64) -> Self {
        Self::new(field, old.map(serde_json::Value::from), Some(new.into()))
    }

    pub fn id(field: impl Into<String>, old: Option<u64>, new: u64) -> Self {
        Self::new(field, old.map(serde_json::Value::from), Some(new.into()))
    }
}

#[derive(Clone, Debug)]
pub struct JournalEntry {
    pub id: u64,
    pub instance_id: u64,
    pub entity_kind: EntityKind,
    pub entity_id: u64,
    pub action: Action,
    pub occurred_at: u64,
    pub actor_id: u64,
    pub source: Source,
    pub correlation_id: Option<String>,
    pub changes: Vec<Change>,
}

impl JournalEntry {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        let entity_kind_name = attributes.require_string("entity_kind")?;

        let entity_kind = EntityKind::from_name(&entity_kind_name).ok_or_else(|| {
            Error::DatabaseStructure(format!("Unknown journal entity kind: {entity_kind_name}"))
        })?;

        let action_name = attributes.require_string("action")?;

        let action = Action::from_name(&action_name).ok_or_else(|| {
            Error::DatabaseStructure(format!("Unknown journal action: {action_name}"))
        })?;

        let source_name = attributes.require_string("source")?;

        let source = Source::from_name(&source_name).ok_or_else(|| {
            Error::DatabaseStructure(format!("Unknown journal source: {source_name}"))
        })?;

        let entity_id_text = attributes.require_string("entity_id")?;

        let entity_id = entity_id_text.parse::<u64>().map_err(|_| {
            Error::DatabaseStructure(format!(
                "Journal entity_id is not a number: {entity_id_text}"
            ))
        })?;

        let changes_text = attributes.require_string("changes")?;

        let changes: Vec<Change> = serde_json::from_str(&changes_text)?;

        Ok(Self {
            id: attributes.require_u64("id")?,
            instance_id: attributes.require_u64("instance_id")?,
            entity_kind,
            entity_id,
            action,
            occurred_at: attributes.require_u64("occurred_at")?,
            actor_id: attributes.require_u64("actor_id")?,
            source,
            correlation_id: attributes.get_string("correlation_id")?,
            changes,
        })
    }
}

#[derive(Clone, Debug)]
pub struct JournalChange {
    pub entry_id: u64,
    pub entity_kind: EntityKind,
    pub entity_id: u64,
    pub occurred_at: u64,
    pub actor_id: u64,
    pub field: String,
    pub new_value: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::Source;

    #[test]
    fn parses_mcp_source() {
        assert_eq!(Source::Mcp.as_str(), "mcp");
        assert_eq!(Source::from_name("mcp"), Some(Source::Mcp));
        assert_eq!(Source::from_name("unknown"), None);
    }
}
