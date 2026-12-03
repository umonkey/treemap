use crate::domain::api_token::ApiTokenService;
use crate::domain::journal::Source;
use crate::services::*;
use crate::types::{Error, Result};

pub async fn revoke_api_token_command() -> Result<()> {
    let value = std::env::args().nth(2).ok_or_else(|| {
        Error::BadRequestMessage("Usage: treemap revoke-api-token TOKEN_ID".to_string())
    })?;

    let id: u64 = value
        .parse()
        .map_err(|_| Error::BadRequestMessage("TOKEN_ID must be a number.".to_string()))?;

    let state = AppState::new()
        .await?
        .with_source(Source::Cli)
        .session_immediate()
        .await?;

    let tokens = state.build::<ApiTokenService>()?;
    tokens.revoke(id).await?;

    state.database.commit().await?;

    println!("Token {id} revoked.");

    Ok(())
}
