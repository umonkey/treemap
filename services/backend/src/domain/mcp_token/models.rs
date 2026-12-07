//! Database models for MCP personal access tokens.

use crate::infra::database::{Attributes, Value};
use crate::types::Result;

/// A token with no successful use for this long is rejected.
pub const IDLE_TTL_SECS: u64 = 90 * 86_400;

#[derive(Clone, Debug)]
pub struct McpToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub token_hash: String,
    pub token_hint: String,
    pub created_at: u64,
    pub last_used_at: Option<u64>,
    pub request_count: u64,
}

impl McpToken {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            user_id: attributes.require_u64("user_id")?,
            name: attributes.require_string("name")?,
            token_hash: attributes.require_string("token_hash")?,
            token_hint: attributes.require_string("token_hint")?,
            created_at: attributes.require_u64("created_at")?,
            last_used_at: attributes.get_u64("last_used_at")?,
            request_count: attributes.require_u64("request_count")?,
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
            (
                "token_hint".to_string(),
                Value::from(self.token_hint.clone()),
            ),
            ("created_at".to_string(), Value::from(self.created_at)),
            ("last_used_at".to_string(), Value::from(self.last_used_at)),
            ("request_count".to_string(), Value::from(self.request_count)),
        ])
    }

    pub fn is_expired(&self, now: u64) -> bool {
        let base = self.last_used_at.unwrap_or(self.created_at);

        now.saturating_sub(base) >= IDLE_TTL_SECS
    }
}

#[cfg(test)]
mod tests {
    use super::{McpToken, IDLE_TTL_SECS};

    fn token(created_at: u64, last_used_at: Option<u64>) -> McpToken {
        McpToken {
            id: 1,
            user_id: 2,
            name: "test".to_string(),
            token_hash: "hash".to_string(),
            token_hint: "abc...xyz".to_string(),
            created_at,
            last_used_at,
            request_count: 0,
        }
    }

    #[test]
    fn expires_after_the_idle_ttl() {
        let now = IDLE_TTL_SECS * 2;

        assert!(!token(now - IDLE_TTL_SECS + 1, None).is_expired(now));
        assert!(token(now - IDLE_TTL_SECS, None).is_expired(now));
        assert!(!token(0, Some(now - IDLE_TTL_SECS + 1)).is_expired(now));
        assert!(token(0, Some(now - IDLE_TTL_SECS)).is_expired(now));
    }
}
