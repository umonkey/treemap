//! Database models for deployment API tokens.

use crate::infra::database::{Attributes, Value};
use crate::types::Result;

#[derive(Clone, Debug)]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub token_hash: String,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
    pub revoked_at: Option<u64>,
}

impl ApiToken {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            user_id: attributes.require_u64("user_id")?,
            name: attributes.require_string("name")?,
            token_hash: attributes.require_string("token_hash")?,
            created_at: attributes.require_u64("created_at")?,
            last_used_at: attributes.get_u64("last_used_at")?,
            revoked_at: attributes.get_u64("revoked_at")?,
        })
    }

    pub fn to_attributes(&self) -> Attributes {
        Attributes::from(&[
            ("id".to_string(), Value::from(self.id)),
            ("user_id".to_string(), Value::from(self.user_id)),
            ("name".to_string(), Value::from(self.name.clone())),
            (
                "token_hash".to_string(),
                Value::from(self.token_hash.clone()),
            ),
            ("created_at".to_string(), Value::from(self.created_at)),
            ("last_used_at".to_string(), Value::from(self.last_used_at)),
            ("revoked_at".to_string(), Value::from(self.revoked_at)),
        ])
    }

    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }
}
