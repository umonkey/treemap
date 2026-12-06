//! Wire shapes of the application API consumed by the bot.

use crate::domain::JournalCursor;
use anyhow::Context;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, Debug, Deserialize)]
pub struct JournalList {
    pub entries: Vec<JournalEntry>,
}

/// The fields of a `GET /api/journal` entry the bot acts on. Unknown fields are
/// ignored by serde; the cursor carries `occurred_at:id`.
#[derive(Clone, Debug, Deserialize)]
pub struct JournalEntry {
    pub cursor: String,
    pub entity_id: String,
    pub action: String,
    pub actor_id: String,
    pub changes: Vec<Change>,
}

impl JournalEntry {
    pub fn parsed_cursor(&self) -> anyhow::Result<JournalCursor> {
        JournalCursor::parse(&self.cursor)
    }

    pub fn entity_id_u64(&self) -> anyhow::Result<u64> {
        self.entity_id
            .parse()
            .with_context(|| format!("Malformed journal entity id: {}", self.entity_id))
    }

    pub fn actor_id_u64(&self) -> anyhow::Result<u64> {
        self.actor_id
            .parse()
            .with_context(|| format!("Malformed journal actor id: {}", self.actor_id))
    }

    pub fn change(&self, field: &str) -> Option<&Change> {
        self.changes.iter().find(|change| change.field == field)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Change {
    pub field: String,
    #[serde(default)]
    pub old: Option<Value>,
    #[serde(default)]
    pub new: Option<Value>,
}

impl Change {
    pub fn new_u64(&self) -> Option<u64> {
        let value = self.new.as_ref()?;

        value
            .as_u64()
            .or_else(|| value.as_str().and_then(|text| text.parse::<u64>().ok()))
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct TreeTag {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TreeRecord {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub species: String,
    #[serde(default)]
    pub height: Option<f64>,
    #[serde(default)]
    pub circumference: Option<f64>,
    #[serde(default)]
    pub diameter: Option<f64>,
    pub state: String,
    pub added_at: u64,
    pub updated_at: u64,
    #[serde(default)]
    pub tags: Vec<TreeTag>,
}

impl TreeRecord {
    pub fn numeric_id(&self) -> anyhow::Result<u64> {
        self.id
            .parse()
            .with_context(|| format!("Malformed tree id: {}", self.id))
    }

    pub fn tag(&self, key: &str) -> Option<&str> {
        self.tags
            .iter()
            .find(|tag| tag.key == key)
            .map(|tag| tag.value.as_str())
    }

    pub fn osm_id(&self) -> anyhow::Result<Option<u64>> {
        match self.tag("osm:id") {
            Some(value) => {
                Ok(Some(value.parse().with_context(|| {
                    format!("Malformed osm:id tag value: {value}")
                })?))
            }
            None => Ok(None),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct TreeList {
    pub trees: Vec<TreeRecord>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TagValueList {
    pub tags: Vec<TagValue>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TagValue {
    pub tree_id: String,
    pub value: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TreeIdList {
    pub ids: Vec<String>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MeResponse {
    pub user: MeUser,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MeUser {
    pub id: String,
}

impl MeUser {
    pub fn numeric_id(&self) -> anyhow::Result<u64> {
        self.id
            .parse()
            .with_context(|| format!("Malformed service user id: {}", self.id))
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

/// The body accepted by `POST /api/trees`.
#[derive(Clone, Debug, Serialize)]
pub struct AddTreePayload {
    pub points: Vec<LatLon>,
    pub species: String,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: String,
    pub year: Option<i64>,
    pub address: Option<String>,
    pub files: Vec<String>,
}

/// The body accepted by `PATCH /api/trees/{id}`. Missing fields mean "no change".
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateTreePayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub species: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub circumference: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diameter: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SetTagPayload<'a> {
    pub value: &'a str,
}

#[derive(Clone, Debug, Serialize)]
pub struct SetStatePayload<'a> {
    pub state: &'a str,
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: &str = r#"{
        "cursor": "1765000000:42",
        "id": "42",
        "entity_kind": "tree",
        "entity_id": "30",
        "action": "merged",
        "occurred_at": 1765000000,
        "actor_id": "9",
        "correlation_id": "abc",
        "source": "web",
        "changes": [
            {"field": "merged_from", "old": null, "new": 31}
        ]
    }"#;

    #[test]
    fn parses_a_merged_journal_entry() {
        let entry: JournalEntry = serde_json::from_str(ENTRY).expect("Cannot parse the entry.");

        assert_eq!(entry.entity_id_u64().expect("Bad id."), 30);
        assert_eq!(entry.actor_id_u64().expect("Bad actor."), 9);
        assert_eq!(
            entry.parsed_cursor().expect("Bad cursor."),
            JournalCursor {
                occurred_at: 1765000000,
                entry_id: 42
            }
        );
        assert_eq!(
            entry.change("merged_from").and_then(Change::new_u64),
            Some(31)
        );
    }

    #[test]
    fn parses_a_tree_with_tags() {
        let tree: TreeRecord = serde_json::from_str(
            r#"{
                "id": "30",
                "lat": 40.1,
                "lon": 44.1,
                "species": "Platanus orientalis",
                "state": "alive",
                "added_at": 100,
                "updated_at": 200,
                "tags": [{"key": "osm:id", "value": "555"}]
            }"#,
        )
        .expect("Cannot parse the tree.");

        assert_eq!(tree.numeric_id().expect("Bad id."), 30);
        assert_eq!(tree.osm_id().expect("Bad tag."), Some(555));
    }

    #[test]
    fn update_payload_serializes_only_present_fields() {
        let payload = UpdateTreePayload {
            lat: Some(40.0),
            lon: Some(44.0),
            ..Default::default()
        };

        let json = serde_json::to_string(&payload).expect("Cannot serialize.");

        assert_eq!(json, r#"{"lat":40.0,"lon":44.0}"#);
    }

    #[test]
    fn parses_tag_value_list_with_next_cursor() {
        let list: TagValueList = serde_json::from_str(
            r#"{
                "tags": [{"tree_id": "30", "value": "555"}],
                "next_cursor": "30"
            }"#,
        )
        .expect("Cannot parse tag value list.");

        assert_eq!(list.tags.len(), 1);
        assert_eq!(list.tags[0].tree_id, "30");
        assert_eq!(list.tags[0].value, "555");
        assert_eq!(list.next_cursor.as_deref(), Some("30"));
    }

    #[test]
    fn parses_tree_id_list_with_next_cursor() {
        let list: TreeIdList = serde_json::from_str(
            r#"{
                "ids": ["10", "20"],
                "next_cursor": "20"
            }"#,
        )
        .expect("Cannot parse tree id list.");

        assert_eq!(list.ids, vec!["10", "20"]);
        assert_eq!(list.next_cursor.as_deref(), Some("20"));
    }

    #[test]
    fn set_state_payload_serializes_state_field() {
        let payload = SetStatePayload { state: "gone" };
        let json = serde_json::to_string(&payload).expect("Cannot serialize.");

        assert_eq!(json, r#"{"state":"gone"}"#);
    }
}
