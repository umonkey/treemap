//! This module contains database models related to users.

use crate::infra::database::{Attributes, Value};
use crate::types::Result;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct User {
    pub id: u64,
    pub instance_id: u64,
    pub email: String,
    pub name: String,
    pub picture: String,
    pub trees_count: i64,
    pub comments_count: i64,
    pub files_count: i64,
    pub last_active_at: u64,
}

impl Default for User {
    fn default() -> Self {
        Self {
            id: 0,
            instance_id: 1,
            email: String::new(),
            name: String::new(),
            picture: String::new(),
            trees_count: 0,
            comments_count: 0,
            files_count: 0,
            last_active_at: 0,
        }
    }
}

/// A user together with their recent contribution count.
#[derive(Clone, Debug, Default)]
pub struct UserActivity {
    pub user: User,
    pub count: u64,
}

impl User {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            instance_id: attributes.require_u64("instance_id")?,
            email: attributes.require_string("email")?,
            name: attributes.require_string("name")?,
            picture: attributes.require_string("picture")?,
            trees_count: attributes.require_i64("trees_count")?,
            comments_count: attributes.require_i64("comments_count")?,
            files_count: attributes.require_i64("files_count")?,
            last_active_at: attributes.get_u64("last_active_at")?.unwrap_or(0),
        })
    }

    pub fn to_attributes(&self) -> Attributes {
        Attributes::from(&[
            ("id".to_string(), Value::from(self.id as i64)),
            (
                "instance_id".to_string(),
                Value::from(self.instance_id as i64),
            ),
            ("email".to_string(), Value::from(self.email.clone())),
            ("name".to_string(), Value::from(self.name.clone())),
            ("picture".to_string(), Value::from(self.picture.clone())),
            ("trees_count".to_string(), Value::from(self.trees_count)),
            (
                "comments_count".to_string(),
                Value::from(self.comments_count),
            ),
            ("files_count".to_string(), Value::from(self.files_count)),
            (
                "last_active_at".to_string(),
                Value::from(self.last_active_at as i64),
            ),
        ])
    }
}
