use super::models::EntityKind;
use crate::types::{Error, Result};
use serde_json::Value;
use std::sync::LazyLock;

/// A tree field that the journal records, and the value a tree has before
/// anyone sets it.
pub struct Field {
    pub name: &'static str,
    pub default: Value,
}

static TREE_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    vec![
        Field {
            name: "species",
            default: Value::String(String::new()),
        },
        Field {
            name: "notes",
            default: Value::Null,
        },
        Field {
            name: "height",
            default: Value::Null,
        },
        Field {
            name: "circumference",
            default: Value::Null,
        },
        Field {
            name: "diameter",
            default: Value::Null,
        },
        Field {
            name: "state",
            default: Value::String("alive".to_string()),
        },
        Field {
            name: "lat",
            default: Value::from(0.0),
        },
        Field {
            name: "lon",
            default: Value::from(0.0),
        },
        Field {
            name: "year",
            default: Value::Null,
        },
        Field {
            name: "address",
            default: Value::Null,
        },
        Field {
            name: "replaces",
            default: Value::Null,
        },
        Field {
            name: "replaced_by",
            default: Value::Null,
        },
        Field {
            name: "thumbnail_file_id",
            default: Value::Null,
        },
        Field {
            name: "merged_from",
            default: Value::Null,
        },
    ]
});

static WATER_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    vec![
        Field {
            name: "lat",
            default: Value::from(0.0),
        },
        Field {
            name: "lon",
            default: Value::from(0.0),
        },
        Field {
            name: "status",
            default: Value::String("operational".to_string()),
        },
    ]
});

static ALERT_FIELDS: LazyLock<Vec<Field>> = LazyLock::new(|| {
    vec![
        Field {
            name: "lat",
            default: Value::from(0.0),
        },
        Field {
            name: "lon",
            default: Value::from(0.0),
        },
        Field {
            name: "description",
            default: Value::Null,
        },
    ]
});

pub fn fields(kind: EntityKind) -> &'static [Field] {
    match kind {
        EntityKind::Tree => TREE_FIELDS.as_slice(),
        EntityKind::WaterSource => WATER_FIELDS.as_slice(),
        EntityKind::Alert => ALERT_FIELDS.as_slice(),
        EntityKind::Panorama | EntityKind::User => &[],
    }
}

fn field(kind: EntityKind, name: &str) -> Option<&'static Field> {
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
