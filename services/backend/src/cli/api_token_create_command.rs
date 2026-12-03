use crate::domain::api_token::ApiTokenService;
use crate::domain::iam::IamService;
use crate::domain::journal::Source;
use crate::domain::user::{User, UserService};
use crate::services::*;
use crate::types::{Error, Result};
use crate::utils::get_unique_id;

const DEFAULT_NAME: &str = "service";

pub async fn create_api_token_command() -> Result<()> {
    let (name, user_id) = parse_args()?;

    let state = AppState::new()
        .await?
        .with_source(Source::Cli)
        .session_immediate()
        .await?;

    let user_id = match user_id {
        Some(user_id) => user_id,
        None => {
            let id = get_unique_id()?;
            let user = User {
                id,
                email: format!("service+{id}@localhost"),
                name: name.clone(),
                picture: String::new(),
                ..Default::default()
            };

            let users = state.build::<UserService>()?;
            users.add_user(&user).await?;

            let iam = state.build::<IamService>()?;
            iam.assign_role(id, "service").await?;

            id
        }
    };

    let tokens = state.build::<ApiTokenService>()?;
    let (plaintext, _token) = tokens.create(user_id, &name).await?;

    state.database.commit().await?;

    println!("{plaintext}");

    Ok(())
}

fn parse_args() -> Result<(String, Option<u64>)> {
    let mut name = DEFAULT_NAME.to_string();
    let mut user_id = None;
    let mut args = std::env::args().skip(2);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--name" => {
                name = args.next().ok_or_else(|| {
                    Error::BadRequestMessage("--name requires a value.".to_string())
                })?;
            }
            "--user" => {
                let value = args.next().ok_or_else(|| {
                    Error::BadRequestMessage("--user requires a value.".to_string())
                })?;
                user_id = Some(value.parse().map_err(|_| {
                    Error::BadRequestMessage("--user must be a number.".to_string())
                })?);
            }
            other => {
                return Err(Error::BadRequestMessage(format!(
                    "Unknown argument {other}. Usage: treemap create-api-token [--name NAME] [--user ID]"
                )));
            }
        }
    }

    Ok((name, user_id))
}
