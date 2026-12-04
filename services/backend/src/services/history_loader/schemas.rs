//! This structure wraps a list of journal changes for a tree.
//! Changes can be made by different users, so the list of users
//! is added to pre-populate the cache.

use crate::actions::user::UserRead;
use crate::domain::journal::JournalChange;
use crate::domain::user::User;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HistoryList {
    pub props: Vec<HistoryChange>,
    pub users: Vec<UserRead>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HistoryChange {
    pub id: String,
    pub added_at: u64,
    pub added_by: String,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct UserHistoryList {
    pub props: Vec<UserHistoryChange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct UserHistoryChange {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub added_at: u64,
    pub name: String,
    pub value: String,
}

impl HistoryList {
    pub fn from_changes(changes: &[JournalChange], users: &[User]) -> HistoryList {
        let props: Vec<HistoryChange> = changes.iter().map(HistoryChange::from).collect();
        let users: Vec<UserRead> = users.iter().map(UserRead::from).collect();

        HistoryList {
            props,
            users,
            next_cursor: None,
        }
    }

    pub fn with_next_cursor(mut self, next_cursor: Option<String>) -> Self {
        self.next_cursor = next_cursor;
        self
    }
}

impl UserHistoryList {
    pub fn from_changes(changes: &[JournalChange]) -> Self {
        let props: Vec<UserHistoryChange> = changes.iter().map(UserHistoryChange::from).collect();

        Self {
            props,
            next_cursor: None,
        }
    }

    pub fn with_next_cursor(mut self, next_cursor: Option<String>) -> Self {
        self.next_cursor = next_cursor;
        self
    }
}

impl From<&JournalChange> for HistoryChange {
    fn from(change: &JournalChange) -> Self {
        HistoryChange {
            id: format!("{}:{}", change.entry_id, change.field),
            added_at: change.occurred_at,
            added_by: change.actor_id.to_string(),
            name: change.field.clone(),
            value: change.new_value.clone().unwrap_or_default(),
        }
    }
}

impl From<&JournalChange> for UserHistoryChange {
    fn from(change: &JournalChange) -> Self {
        UserHistoryChange {
            id: format!("{}:{}", change.entry_id, change.field),
            entity_type: change.entity_kind.as_str().to_string(),
            entity_id: change.entity_id.to_string(),
            added_at: change.occurred_at,
            name: change.field.clone(),
            value: change.new_value.clone().unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::journal::EntityKind;

    fn change() -> JournalChange {
        JournalChange {
            entry_id: 1,
            entity_kind: EntityKind::Tree,
            entity_id: 42,
            occurred_at: 2,
            actor_id: 3,
            field: "notes".to_string(),
            new_value: None,
        }
    }

    #[test]
    fn test_history_renders_a_null_value_as_an_empty_string() {
        let read = HistoryChange::from(&change());

        assert_eq!(read.value, "");
        assert_eq!(read.id, "1:notes");
        assert_eq!(read.added_at, 2);
        assert_eq!(read.added_by, "3");
        assert_eq!(read.name, "notes");
    }

    #[test]
    fn test_history_serializes_props_and_users() {
        let list = HistoryList {
            props: vec![HistoryChange::from(&change())],
            users: Vec::new(),
            next_cursor: None,
        };

        let json = serde_json::to_value(&list).expect("Error serializing history.");

        assert!(json.get("props").is_some());
        assert!(json.get("users").is_some());
        assert!(json.get("next_cursor").is_none());
    }

    #[test]
    fn test_user_history_serializes_entity_fields_without_added_by() {
        let list = UserHistoryList::from_changes(&[change()]);
        let json = serde_json::to_value(&list).expect("Error serializing user history.");

        let prop = json
            .get("props")
            .and_then(|props| props.get(0))
            .expect("Expected first user history prop.");

        assert_eq!(prop.get("id"), Some(&serde_json::json!("1:notes")));
        assert_eq!(prop.get("entity_type"), Some(&serde_json::json!("tree")));
        assert_eq!(prop.get("entity_id"), Some(&serde_json::json!("42")));
        assert_eq!(prop.get("added_at"), Some(&serde_json::json!(2)));
        assert_eq!(prop.get("name"), Some(&serde_json::json!("notes")));
        assert_eq!(prop.get("value"), Some(&serde_json::json!("")));
        assert!(prop.get("added_by").is_none());
        assert!(json.get("users").is_none());
        assert!(json.get("next_cursor").is_none());
    }
}
