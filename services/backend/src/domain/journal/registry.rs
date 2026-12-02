use super::models::EntityKind;
use crate::types::{Error, Result};
use serde_json::Value;
use std::sync::LazyLock;

/// A tree field that the journal records, with the column that stores it and
/// the value a tree has before anyone sets it. A `None` column marks a
/// journal-only field that has no `trees` column.
pub struct Field {
    pub name: &'static str,
    pub column: Option<&'static str>,
    pub default: Value,
}

static TREE_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    vec![
        Field {
            name: "species",
            column: Some("species"),
            default: Value::String(String::new()),
        },
        Field {
            name: "notes",
            column: Some("notes"),
            default: Value::Null,
        },
        Field {
            name: "height",
            column: Some("height"),
            default: Value::Null,
        },
        Field {
            name: "circumference",
            column: Some("circumference"),
            default: Value::Null,
        },
        Field {
            name: "diameter",
            column: Some("diameter"),
            default: Value::Null,
        },
        Field {
            name: "state",
            column: Some("state"),
            default: Value::String("alive".to_string()),
        },
        Field {
            name: "lat",
            column: Some("lat"),
            default: Value::from(0.0),
        },
        Field {
            name: "lon",
            column: Some("lon"),
            default: Value::from(0.0),
        },
        Field {
            name: "year",
            column: Some("year"),
            default: Value::Null,
        },
        Field {
            name: "address",
            column: Some("address"),
            default: Value::Null,
        },
        Field {
            name: "replaces",
            column: Some("replaces"),
            default: Value::Null,
        },
        Field {
            name: "replaced_by",
            column: Some("replaced_by"),
            default: Value::Null,
        },
        Field {
            name: "osm_id",
            column: Some("osm_id"),
            default: Value::Null,
        },
        Field {
            name: "thumbnail_file_id",
            column: Some("thumbnail_file_id"),
            default: Value::Null,
        },
        Field {
            name: "merged_from",
            column: None,
            default: Value::Null,
        },
    ]
});

pub fn fields(kind: EntityKind) -> &'static [Field] {
    match kind {
        EntityKind::Tree => TREE_FIELDS.as_slice(),
        EntityKind::WaterSource | EntityKind::Panorama | EntityKind::User => &[],
    }
}

pub fn field(kind: EntityKind, name: &str) -> Option<&'static Field> {
    fields(kind).iter().find(|field| field.name == name)
}

pub fn validate(kind: EntityKind, name: &str) -> Result<()> {
    if field(kind, name).is_some() {
        return Ok(());
    }

    Err(Error::DatabaseStructure(format!(
        "Unknown field {name} for entity kind {}",
        kind.as_str()
    )))
}
