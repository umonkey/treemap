use super::{McpToken, McpTokenRepository};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{base64url_encode, get_timestamp, get_unique_id, sha256_hex};
use rand::rngs::OsRng;
use rand::RngCore;
use std::sync::Arc;

const TOKEN_BYTES: usize = 32;
const TOKEN_LENGTH: usize = 43;

pub struct McpTokenService {
    tokens: Arc<McpTokenRepository>,
}

impl McpTokenService {
    pub async fn create(&self, user_id: u64, name: &str) -> Result<(String, McpToken)> {
        let id = get_unique_id()?;
        let mut bytes = [0u8; TOKEN_BYTES];
        OsRng.fill_bytes(&mut bytes);
        let plaintext = base64url_encode(&bytes);

        let token = McpToken {
            id,
            user_id,
            name: name.to_string(),
            token_hash: sha256_hex(&plaintext),
            token_hint: hint_for(&plaintext),
            created_at: get_timestamp(),
            last_used_at: None,
            request_count: 0,
        };

        self.tokens.add(&token).await?;

        Ok((plaintext, token))
    }

    pub async fn authenticate(&self, plaintext: &str) -> Result<McpToken> {
        if plaintext.len() != TOKEN_LENGTH || !plaintext.bytes().all(is_token_char) {
            return Err(Error::BadAuthToken);
        }

        let token_hash = sha256_hex(plaintext);
        let token = self
            .tokens
            .find_by_hash(&token_hash)
            .await?
            .ok_or(Error::BadAuthToken)?;

        if token.token_hash != token_hash || token.is_expired(get_timestamp()) {
            return Err(Error::BadAuthToken);
        }

        // Recording use is not part of authentication; a failed update must
        // not reject an otherwise valid token.
        let _ = self.tokens.record_use(token.id, get_timestamp()).await;

        Ok(token)
    }

    pub async fn list(&self, user_id: u64) -> Result<Vec<McpToken>> {
        self.tokens.list_for_user(user_id).await
    }

    pub async fn delete(&self, user_id: u64, id: u64) -> Result<()> {
        self.tokens.delete(user_id, id).await
    }
}

fn is_token_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

fn hint_for(plaintext: &str) -> String {
    let start = &plaintext[..3];
    let end = &plaintext[plaintext.len() - 3..];

    format!("{start}...{end}")
}

impl Injectable for McpTokenService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            tokens: Arc::new(ctx.build::<McpTokenRepository>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::mcp_token::models::IDLE_TTL_SECS;
    use crate::infra::database::Value;
    use crate::services::{AppState, Context, ContextExt};

    async fn setup() -> (AppState, McpTokenService) {
        let state = AppState::new().await.expect("Error creating app state.");

        let service = state
            .build::<McpTokenService>()
            .expect("Error creating McpTokenService.");

        (state, service)
    }

    #[test]
    fn builds_hint_from_the_first_and_last_three_characters() {
        assert_eq!(
            hint_for("drDabcdefghijklmnopqrstuvwxyz0123456789Sm0"),
            "drD...Sm0"
        );
    }

    #[tokio::test]
    async fn creates_and_authenticates_a_token() {
        let (_state, service) = setup().await;

        let (plaintext, token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        assert_eq!(plaintext.len(), 43);
        assert_eq!(token.token_hash.len(), 64);
        assert_eq!(token.token_hash, sha256_hex(&plaintext));
        assert_eq!(
            token.token_hint,
            format!(
                "{}...{}",
                &plaintext[..3],
                &plaintext[plaintext.len() - 3..]
            )
        );

        let authenticated = service
            .authenticate(&plaintext)
            .await
            .expect("Error authenticating the token.");

        assert_eq!(authenticated.id, token.id);
        assert_eq!(authenticated.user_id, 7);
    }

    #[tokio::test]
    async fn records_use_and_increments_the_request_count() {
        let (_state, service) = setup().await;

        let (plaintext, token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        service
            .authenticate(&plaintext)
            .await
            .expect("Error authenticating the token.");
        service
            .authenticate(&plaintext)
            .await
            .expect("Error authenticating the token.");

        let listed = service.list(7).await.expect("Error listing tokens.");

        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, token.id);
        assert_eq!(listed[0].request_count, 2);
        assert!(listed[0].last_used_at.is_some());
    }

    #[tokio::test]
    async fn rejects_malformed_and_unknown_tokens() {
        let (_state, service) = setup().await;

        service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        let short = service.authenticate("too-short").await;
        assert!(matches!(short, Err(Error::BadAuthToken)));

        let invalid_chars = service.authenticate(&"!".repeat(43)).await;
        assert!(matches!(invalid_chars, Err(Error::BadAuthToken)));

        let unknown = service.authenticate(&"a".repeat(43)).await;
        assert!(matches!(unknown, Err(Error::BadAuthToken)));
    }

    #[tokio::test]
    async fn rejects_expired_tokens() {
        let (state, service) = setup().await;

        let (plaintext, token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        let old = get_timestamp() - IDLE_TTL_SECS - 1;
        state
            .database()
            .execute_sql(
                "UPDATE mcp_tokens SET created_at = ?, last_used_at = ? WHERE id = ?",
                &[Value::from(old), Value::from(old), Value::from(token.id)],
            )
            .await
            .expect("Error expiring the token.");

        let result = service.authenticate(&plaintext).await;

        assert!(matches!(result, Err(Error::BadAuthToken)));
    }

    #[tokio::test]
    async fn deletes_tokens_scoped_to_the_user() {
        let (_state, service) = setup().await;

        let (plaintext, token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        service
            .delete(8, token.id)
            .await
            .expect("Error deleting another user's token.");
        service
            .authenticate(&plaintext)
            .await
            .expect("A user's delete must not remove another user's token.");

        service
            .delete(7, token.id)
            .await
            .expect("Error deleting the token.");

        let result = service.authenticate(&plaintext).await;
        assert!(matches!(result, Err(Error::BadAuthToken)));

        let listed = service.list(7).await.expect("Error listing tokens.");
        assert!(listed.is_empty());
    }
}
