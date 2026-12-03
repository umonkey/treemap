use super::{ApiToken, ApiTokenRepository};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::sync::Arc;

const TOKEN_PREFIX: &str = "tm_";
const SECRET_BYTES: usize = 32;
const TOUCH_INTERVAL: u64 = 60;

pub struct ApiTokenService {
    tokens: Arc<ApiTokenRepository>,
}

impl ApiTokenService {
    pub async fn create(&self, user_id: u64, name: &str) -> Result<(String, ApiToken)> {
        let id = get_unique_id()?;
        let mut bytes = [0u8; SECRET_BYTES];
        OsRng.fill_bytes(&mut bytes);
        let secret = hex::encode(bytes);
        let token_hash = hash_secret(&secret);

        let token = ApiToken {
            id,
            user_id,
            name: name.to_string(),
            token_hash,
            created_at: get_timestamp(),
            last_used_at: None,
            revoked_at: None,
        };

        self.tokens.add(&token).await?;

        let plaintext = format!("{TOKEN_PREFIX}{id}_{secret}");

        Ok((plaintext, token))
    }

    pub async fn authenticate(&self, plaintext: &str) -> Result<u64> {
        let (id, secret) = parse_plaintext(plaintext).ok_or(Error::BadAuthToken)?;
        let token_hash = hash_secret(secret);
        let token = self
            .tokens
            .find_by_hash(&token_hash)
            .await?
            .ok_or(Error::BadAuthToken)?;

        if token.id != id || token.is_revoked() || token.token_hash != token_hash {
            return Err(Error::BadAuthToken);
        }

        let now = get_timestamp();
        let stale = token
            .last_used_at
            .is_none_or(|last_used_at| now.saturating_sub(last_used_at) >= TOUCH_INTERVAL);

        if stale {
            // Recording use is not part of authentication; a failed update
            // must not reject an otherwise valid token.
            let _ = self.tokens.touch(token.id).await;
        }

        Ok(token.user_id)
    }

    pub async fn revoke(&self, id: u64) -> Result<()> {
        self.tokens.revoke(id).await
    }
}

fn parse_plaintext(plaintext: &str) -> Option<(u64, &str)> {
    let rest = plaintext.strip_prefix(TOKEN_PREFIX)?;
    let (id, secret) = rest.split_once('_')?;
    let id = id.parse().ok()?;

    if secret.is_empty() {
        return None;
    }

    Some((id, secret))
}

fn hash_secret(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

impl Injectable for ApiTokenService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            tokens: Arc::new(ctx.build::<ApiTokenRepository>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> ApiTokenService {
        let state = AppState::new().await.expect("Error creating app state.");

        state
            .build::<ApiTokenService>()
            .expect("Error creating ApiTokenService.")
    }

    #[tokio::test]
    async fn test_api_token_hash_round_trip() {
        let service = setup().await;

        let (plaintext, token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        assert!(plaintext.starts_with(&format!("tm_{}_", token.id)));
        assert_eq!(token.token_hash.len(), 64);

        let user_id = service
            .authenticate(&plaintext)
            .await
            .expect("Error authenticating the token.");

        assert_eq!(user_id, 7);
    }

    #[tokio::test]
    async fn test_api_token_revoked_is_rejected() {
        let service = setup().await;

        let (plaintext, token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        service
            .revoke(token.id)
            .await
            .expect("Error revoking the token.");

        let result = service.authenticate(&plaintext).await;

        assert!(matches!(result, Err(Error::BadAuthToken)));
    }

    #[tokio::test]
    async fn test_api_token_wrong_secret_is_rejected() {
        let service = setup().await;

        let (plaintext, _token) = service
            .create(7, "service")
            .await
            .expect("Error creating a token.");

        let wrong = format!("{plaintext}0");
        let result = service.authenticate(&wrong).await;

        assert!(matches!(result, Err(Error::BadAuthToken)));
    }
}
