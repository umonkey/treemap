use crate::actions::file::FileRead;
use crate::domain::user::User;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct UserRead {
    pub id: String,
    pub name: String,
    pub picture: String,
    pub trees_count: i64,
    pub comments_count: i64,
    pub files_count: i64,
}

#[derive(Debug, Serialize)]
pub struct FileList {
    pub files: Vec<FileRead>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl UserRead {
    pub fn from_domain(user: User) -> Self {
        UserRead {
            id: user.id.to_string(),
            name: user.name.clone(),
            picture: user.picture.clone(),
            trees_count: user.trees_count,
            comments_count: user.comments_count,
            files_count: user.files_count,
        }
    }
}

impl From<User> for UserRead {
    fn from(user: User) -> Self {
        Self::from_domain(user)
    }
}

impl From<&User> for UserRead {
    fn from(user: &User) -> Self {
        Self::from_domain(user.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_read_omits_email() {
        let user = User {
            id: 12345,
            name: "Alice".to_string(),
            picture: "http://example.com/".to_string(),
            email: "alice@example.com".to_string(),
            ..Default::default()
        };

        let json = serde_json::to_value(UserRead::from_domain(user))
            .expect("Error serializing user read.");

        assert_eq!(json.get("id"), Some(&serde_json::json!("12345")));
        assert!(json.get("email").is_none());
    }
}
