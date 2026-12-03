//! Database model for stored idempotent write responses.

use crate::infra::database::{Attributes, Value};
use crate::types::Result;

#[derive(Clone, Debug)]
pub struct IdempotencyRecord {
    pub user_id: u64,
    pub key: String,
    pub request_hash: String,
    pub response_status: u16,
    pub response_body: String,
    pub created_at: u64,
}

impl IdempotencyRecord {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            user_id: attributes.require_u64("user_id")?,
            key: attributes.require_string("key")?,
            request_hash: attributes.require_string("request_hash")?,
            response_status: attributes.require_u64("response_status")? as u16,
            response_body: attributes.require_string("response_body")?,
            created_at: attributes.require_u64("created_at")?,
        })
    }

    pub fn to_attributes(&self) -> Attributes {
        Attributes::from(&[
            ("user_id".to_string(), Value::from(self.user_id)),
            ("key".to_string(), Value::from(self.key.clone())),
            (
                "request_hash".to_string(),
                Value::from(self.request_hash.clone()),
            ),
            (
                "response_status".to_string(),
                Value::from(i64::from(self.response_status)),
            ),
            (
                "response_body".to_string(),
                Value::from(self.response_body.clone()),
            ),
            ("created_at".to_string(), Value::from(self.created_at)),
        ])
    }
}
