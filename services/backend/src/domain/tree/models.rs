//! This is how a single tree is stored in the database.

use crate::domain::journal::{fields, Change, EntityKind};
use crate::infra::database::{Attributes, Value};
use crate::types::Result;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value as JsonValue;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TreeState {
    #[default]
    Alive,
    Dead,
    Stump,
    Gone,
    Replaced,
    Error,
    Placeholder,
    Unknown,
}

impl TreeState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Alive => "alive",
            Self::Dead => "dead",
            Self::Stump => "stump",
            Self::Gone => "gone",
            Self::Replaced => "replaced",
            Self::Error => "error",
            Self::Placeholder => "placeholder",
            Self::Unknown => "unknown",
        }
    }

    #[allow(dead_code)]
    pub fn is_alive(&self) -> bool {
        matches!(self, Self::Alive)
    }

    pub fn is_existing(&self) -> bool {
        !matches!(self, Self::Gone | Self::Stump | Self::Replaced)
    }
}

impl fmt::Display for TreeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl From<&str> for TreeState {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "alive" | "healthy" | "sick" | "deformed" => Self::Alive,
            "dead" => Self::Dead,
            "stump" => Self::Stump,
            "gone" => Self::Gone,
            "replaced" => Self::Replaced,
            "error" => Self::Error,
            "placeholder" => Self::Placeholder,
            "unknown" => Self::Unknown,
            _ => Self::Unknown,
        }
    }
}

impl From<String> for TreeState {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}

impl FromStr for TreeState {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(Self::from(s))
    }
}

impl Serialize for TreeState {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TreeState {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s))
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct TreeLocation {
    pub id: u64,
    pub lat: f64,
    pub lon: f64,
    pub state: TreeState,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Tree {
    pub id: u64,
    pub osm_id: Option<u64>,
    pub lat: f64,
    pub lon: f64,
    pub species: String,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: TreeState,
    pub added_at: u64,
    pub added_by: u64,
    pub updated_at: u64,
    pub updated_by: u64,
    pub thumbnail_file_id: Option<u64>,
    pub year: Option<i64>,
    pub address: Option<String>,
    pub like_count: i64,

    pub height_updated_at: u64,
    pub diameter_updated_at: u64,
    pub circumference_updated_at: u64,
    pub images_updated_at: u64,
    pub observations_updated_at: u64,

    // The number of comments for this tree.
    pub comment_count: u64,

    // The tree that was replaced by this one.
    pub replaces: Option<u64>,

    // The tree that succeeded this one.
    pub replaced_by: Option<u64>,
    pub osm_version: Option<u64>,
    pub last_sync_at: Option<u64>,
}

impl Tree {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            osm_id: attributes.get_u64("osm_id")?,
            lat: attributes.require_f64("lat")?,
            lon: attributes.require_f64("lon")?,
            species: attributes.require_string("species")?,
            notes: attributes.get_string("notes")?,
            height: attributes.get_f64("height")?,
            circumference: attributes.get_f64("circumference")?,
            diameter: attributes.get_f64("diameter")?,
            state: TreeState::from(attributes.require_string("state")?.as_str()),
            added_at: attributes.require_u64("added_at")?,
            updated_at: attributes.require_u64("updated_at")?,
            updated_by: attributes.require_u64("updated_by")?,
            added_by: attributes.require_u64("added_by")?,
            thumbnail_file_id: attributes.get_u64("thumbnail_file_id")?,
            year: attributes.get_i64("year")?,
            address: attributes.get_string("address")?,
            like_count: attributes.get_i64("like_count")?.unwrap_or(0),

            height_updated_at: attributes.get_u64("height_updated_at")?.unwrap_or(0),
            diameter_updated_at: attributes.get_u64("diameter_updated_at")?.unwrap_or(0),
            circumference_updated_at: attributes.get_u64("circumference_updated_at")?.unwrap_or(0),
            images_updated_at: attributes.get_u64("images_updated_at")?.unwrap_or(0),
            observations_updated_at: attributes.get_u64("observations_updated_at")?.unwrap_or(0),

            comment_count: attributes.get_u64("comment_count")?.unwrap_or(0),
            replaces: attributes.get_u64("replaces")?,
            replaced_by: attributes.get_u64("replaced_by")?,
            osm_version: attributes.get_u64("osm_version")?,
            last_sync_at: attributes.get_u64("last_sync_at")?,
        })
    }

    pub fn to_attributes(&self) -> Attributes {
        Attributes::from(&[
            ("id".to_string(), Value::from(self.id as i64)),
            (
                "osm_id".to_string(),
                match self.osm_id {
                    Some(value) => Value::from(value as i64),
                    None => Value::Null,
                },
            ),
            ("lat".to_string(), Value::from(self.lat)),
            ("lon".to_string(), Value::from(self.lon)),
            ("species".to_string(), Value::from(self.species.clone())),
            ("notes".to_string(), Value::from(self.notes.clone())),
            ("height".to_string(), Value::from(self.height)),
            ("circumference".to_string(), Value::from(self.circumference)),
            ("diameter".to_string(), Value::from(self.diameter)),
            ("state".to_string(), Value::from(self.state.as_str())),
            ("added_at".to_string(), Value::from(self.added_at as i64)),
            (
                "updated_at".to_string(),
                Value::from(self.updated_at as i64),
            ),
            (
                "updated_by".to_string(),
                Value::from(self.updated_by as i64),
            ),
            ("added_by".to_string(), Value::from(self.added_by as i64)),
            (
                "thumbnail_file_id".to_string(),
                Self::oi64(&self.thumbnail_file_id),
            ),
            ("year".to_string(), Value::from(self.year)),
            ("address".to_string(), Value::from(self.address.clone())),
            ("like_count".to_string(), Value::from(self.like_count)),
            (
                "height_updated_at".to_string(),
                Value::from(self.height_updated_at as i64),
            ),
            (
                "diameter_updated_at".to_string(),
                Value::from(self.diameter_updated_at as i64),
            ),
            (
                "circumference_updated_at".to_string(),
                Value::from(self.circumference_updated_at as i64),
            ),
            (
                "images_updated_at".to_string(),
                Value::from(self.images_updated_at as i64),
            ),
            (
                "observations_updated_at".to_string(),
                Value::from(self.observations_updated_at as i64),
            ),
            (
                "comment_count".to_string(),
                Value::from(self.comment_count as i64),
            ),
            (
                "replaces".to_string(),
                match self.replaces {
                    Some(value) => Value::from(value as i64),
                    None => Value::Null,
                },
            ),
            (
                "replaced_by".to_string(),
                match self.replaced_by {
                    Some(value) => Value::from(value as i64),
                    None => Value::Null,
                },
            ),
            ("osm_version".to_string(), Value::from(self.osm_version)),
            ("last_sync_at".to_string(), Value::from(self.last_sync_at)),
        ])
    }

    pub fn is_existing(&self) -> bool {
        self.state.is_existing()
    }

    #[allow(dead_code)]
    pub fn is_alive(&self) -> bool {
        self.state.is_alive()
    }

    pub fn get_genus(&self) -> Option<String> {
        if self.species.to_lowercase().contains("unknown") {
            return None;
        }

        self.species.split_whitespace().next().map(str::to_string)
    }

    pub fn get_full_species(&self) -> Option<String> {
        if self.species.is_empty() {
            return None;
        }

        if self.species.to_lowercase().contains("unknown") {
            return None;
        }

        if !self.species.contains(" ") {
            return None;
        }

        Some(self.species.clone())
    }

    /// The tracked fields that differ between this tree and `old`, in registry
    /// order. Counters, derived timestamps and sync bookkeeping are not tracked.
    pub fn tracked_changes(&self, old: &Tree) -> Vec<Change> {
        let mut changes = Vec::new();

        for field in fields(EntityKind::Tree) {
            let Some(new_value) = self.journal_value(field.name) else {
                continue;
            };

            let Some(old_value) = old.journal_value(field.name) else {
                continue;
            };

            if new_value != old_value {
                changes.push(Change::new(field.name, Some(old_value), Some(new_value)));
            }
        }

        changes
    }

    /// The tracked fields that differ from their registry defaults, for a
    /// `created` entry. Folding a tree starts from those defaults.
    pub fn creation_changes(&self) -> Vec<Change> {
        let mut changes = Vec::new();

        for field in fields(EntityKind::Tree) {
            let Some(value) = self.journal_value(field.name) else {
                continue;
            };

            if value != field.default {
                changes.push(Change::new(field.name, None, Some(value)));
            }
        }

        changes
    }

    fn journal_value(&self, name: &str) -> Option<JsonValue> {
        match name {
            "species" => Some(JsonValue::String(self.species.clone())),
            "notes" => Some(optional_text(&self.notes)),
            "height" => Some(optional_number(self.height)),
            "circumference" => Some(optional_number(self.circumference)),
            "diameter" => Some(optional_number(self.diameter)),
            "state" => Some(JsonValue::String(self.state.as_str().to_string())),
            "lat" => Some(JsonValue::from(self.lat)),
            "lon" => Some(JsonValue::from(self.lon)),
            "year" => Some(optional_i64(self.year)),
            "address" => Some(optional_text(&self.address)),
            "replaces" => Some(optional_u64(self.replaces)),
            "replaced_by" => Some(optional_u64(self.replaced_by)),
            "osm_id" => Some(optional_u64(self.osm_id)),
            "thumbnail_file_id" => Some(optional_u64(self.thumbnail_file_id)),
            _ => None,
        }
    }

    fn oi64(value: &Option<u64>) -> Value {
        match value {
            Some(value) => Value::from(*value as i64),
            _ => Value::Null,
        }
    }
}

fn optional_text(value: &Option<String>) -> JsonValue {
    match value {
        Some(value) => JsonValue::String(value.clone()),
        None => JsonValue::Null,
    }
}

fn optional_number(value: Option<f64>) -> JsonValue {
    match value {
        Some(value) => JsonValue::from(value),
        None => JsonValue::Null,
    }
}

fn optional_i64(value: Option<i64>) -> JsonValue {
    match value {
        Some(value) => JsonValue::from(value),
        None => JsonValue::Null,
    }
}

fn optional_u64(value: Option<u64>) -> JsonValue {
    match value {
        Some(value) => JsonValue::from(value),
        None => JsonValue::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(species: &str) -> Tree {
        Tree {
            species: species.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn get_genus_returns_the_first_word_of_a_multi_word_species() {
        assert_eq!(tree("Tilia cordata").get_genus(), Some("Tilia".to_string()));
    }

    #[test]
    fn get_genus_returns_the_whole_single_word_species() {
        assert_eq!(tree("Tilia").get_genus(), Some("Tilia".to_string()));
    }

    #[test]
    fn get_genus_returns_none_for_an_empty_species() {
        assert_eq!(tree("").get_genus(), None);
    }

    #[test]
    fn get_genus_returns_none_for_a_whitespace_only_species() {
        assert_eq!(tree("   ").get_genus(), None);
    }

    #[test]
    fn get_genus_returns_none_for_a_capitalized_unknown_species() {
        assert_eq!(tree("Unknown").get_genus(), None);
    }

    #[test]
    fn get_genus_returns_none_for_a_species_containing_unknown() {
        assert_eq!(tree("unknown tree").get_genus(), None);
    }

    #[test]
    fn creation_changes_records_only_non_default_fields() {
        let tree = Tree {
            lat: 40.0,
            lon: 44.0,
            species: "Tilia cordata".to_string(),
            ..Default::default()
        };

        let changes = tree.creation_changes();
        let fields: Vec<&str> = changes.iter().map(|change| change.field.as_str()).collect();

        assert_eq!(fields, vec!["species", "lat", "lon"]);
    }

    #[test]
    fn tracked_changes_records_lat_and_lon_separately() {
        let old = Tree {
            lat: 40.0,
            lon: 44.0,
            ..Default::default()
        };

        let new = Tree {
            lat: 40.1,
            lon: 44.2,
            ..old.clone()
        };

        let changes = new.tracked_changes(&old);
        let fields: Vec<&str> = changes.iter().map(|change| change.field.as_str()).collect();

        assert_eq!(fields, vec!["lat", "lon"]);
    }

    #[test]
    fn tracked_changes_skips_untracked_fields() {
        let old = Tree {
            lat: 40.0,
            lon: 44.0,
            ..Default::default()
        };

        let new = Tree {
            like_count: 10,
            comment_count: 5,
            updated_at: 123,
            updated_by: 9,
            ..old.clone()
        };

        assert!(new.tracked_changes(&old).is_empty());
    }
}
