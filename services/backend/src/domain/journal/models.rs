use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityKind {
    Tree,
    WaterSource,
    Panorama,
    User,
}

impl EntityKind {
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Tree, "tree"),
        (Self::WaterSource, "water_source"),
        (Self::Panorama, "panorama"),
        (Self::User, "user"),
    ];

    pub fn as_str(&self) -> &'static str {
        let name = match self {
            Self::Tree => "tree",
            Self::WaterSource => "water_source",
            Self::Panorama => "panorama",
            Self::User => "user",
        };

        // The exhaustive match forces a new variant to be named here; the
        // table above is the list callers iterate, so keep the two in step.
        debug_assert!(Self::ALL.contains(&(*self, name)));

        name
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Web,
    Cli,
    System,
}

impl Source {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Cli => "cli",
            Self::System => "system",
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
    pub entity_kind: EntityKind,
    pub entity_id: u64,
    pub action: Action,
    pub occurred_at: u64,
    pub actor_id: u64,
    pub source: Source,
    pub correlation_id: Option<String>,
    pub changes: Vec<Change>,
}

#[derive(Clone, Debug)]
pub struct JournalChange {
    pub entry_id: u64,
    pub occurred_at: u64,
    pub actor_id: u64,
    pub action: String,
    pub change_index: i64,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}
