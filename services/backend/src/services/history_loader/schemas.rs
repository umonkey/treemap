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

#[cfg(test)]
mod tests {
    use super::*;

    fn change() -> JournalChange {
        JournalChange {
            entry_id: 1,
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
}
