use super::schemas::*;
use crate::domain::iam::IamService;
use crate::domain::instance::InstanceService;
use crate::domain::user::{User, UserService};
use crate::infra::google_auth::{AuthResponse, GoogleAuthClient};
use crate::infra::tokens::{TokenClaims, TokenService};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
use log::{debug, info};
use std::sync::Arc;
use url::Url;

const TOKEN_TTL: u64 = 30 * 86400; // 30 days

pub struct LoginService {
    tokens: Arc<TokenService>,
    user_service: Arc<UserService>,
    iam_service: Arc<IamService>,
    instance_service: Arc<InstanceService>,
    auth: GoogleAuthClient,
}

impl LoginService {
    pub async fn login_google(&self, req: GoogleAuthCallbackPayload) -> Result<String> {
        debug!("Authenticating a Google user.");

        let url = Url::parse(&req.state).map_err(|_| Error::BadCallback)?;
        let domain = url.host_str().ok_or(Error::BadCallback)?;
        let instance = self.instance_service.validate_instance(domain).await?;

        let userinfo = self.auth.verify_token(&req.access_token).await?;
        let user = self.get_user(instance.id, &userinfo).await?;

        let token = self.tokens.encode(&TokenClaims {
            exp: get_timestamp() + TOKEN_TTL,
            sub: user.id.to_string(),
            instance_id: Some(instance.id),
        })?;

        let redirect = self.get_redirect_url(&req.state, &token)?;
        Ok(redirect)
    }

    async fn get_user(&self, instance_id: u64, userinfo: &AuthResponse) -> Result<User> {
        if let Ok(user) = self
            .user_service
            .get_user_by_email(instance_id, &userinfo.email)
            .await
        {
            debug!("Found a user with email {}.", userinfo.email);
            return Ok(user);
        }

        debug!("Creating a new user with email {}.", userinfo.email);

        let user = User {
            id: get_unique_id()?,
            instance_id,
            email: userinfo.email.clone(),
            name: userinfo.name.clone(),
            picture: userinfo.picture.clone(),
            ..Default::default()
        };

        self.user_service.add_user(&user).await?;
        self.iam_service.assign_default_role(user.id).await?;

        info!(
            "Created a new user with email {} and id {}.",
            user.email, user.id
        );

        Ok(user)
    }

    fn get_redirect_url(&self, target: &str, token: &str) -> Result<String> {
        let origin = Url::parse(target)
            .map_err(|_| Error::BadCallback)?
            .origin()
            .unicode_serialization();

        debug!("Auth callback: origin={origin}, token={token}, target={target}");

        let callback = format!("{origin}/auth?token={token}&state={target}");
        Ok(callback)
    }
}

impl Injectable for LoginService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            tokens: ctx.tokens(),
            user_service: Arc::new(ctx.build::<UserService>()?),
            iam_service: Arc::new(ctx.build::<IamService>()?),
            instance_service: Arc::new(ctx.build::<InstanceService>()?),
            auth: GoogleAuthClient::new(),
        })
    }
}
