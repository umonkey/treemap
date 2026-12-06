use super::schemas::*;
use crate::domain::iam::IamService;
use crate::domain::instance::models::Instance;
use crate::domain::instance::InstanceService;
use crate::domain::user::{User, UserService, UserUpdate};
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
        let user = self.get_user(&instance, &userinfo).await?;

        let token = self.tokens.encode(&TokenClaims {
            exp: get_timestamp() + TOKEN_TTL,
            sub: user.id.to_string(),
            instance_id: Some(instance.id),
        })?;

        let redirect = self.get_redirect_url(&req.state, &token)?;
        Ok(redirect)
    }

    async fn get_user(&self, instance: &Instance, userinfo: &AuthResponse) -> Result<User> {
        match self
            .user_service
            .get_user_by_email(instance.id, &userinfo.email)
            .await
        {
            Ok(mut user) => {
                debug!("Found a user with email {}.", userinfo.email);

                let name = (user.name.is_empty() && !userinfo.name.is_empty())
                    .then(|| userinfo.name.clone());
                let picture = (user.picture.is_empty() && !userinfo.picture.is_empty())
                    .then(|| userinfo.picture.clone());

                if name.is_some() || picture.is_some() {
                    if let Some(ref n) = name {
                        user.name = n.clone();
                    }

                    if let Some(ref p) = picture {
                        user.picture = p.clone();
                    }

                    self.user_service
                        .update_user(user.id, UserUpdate { name, picture })
                        .await?;
                }

                return Ok(user);
            }
            Err(Error::UserNotFound) => {
                if instance.is_private {
                    return Err(Error::AccessDenied);
                }
            }
            Err(e) => return Err(e),
        }

        debug!("Creating a new user with email {}.", userinfo.email);

        let user = User {
            id: get_unique_id()?,
            instance_id: instance.id,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    fn sample_userinfo(email: &str) -> AuthResponse {
        AuthResponse {
            id: "google-123".to_string(),
            email: email.to_string(),
            verified_email: true,
            name: "Alice".to_string(),
            picture: "https://example.com/alice.png".to_string(),
            locale: None,
        }
    }

    #[tokio::test]
    async fn test_private_instance_rejects_unknown_email() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<LoginService>()
            .expect("Error creating LoginService.");

        let instance = Instance {
            id: 1,
            is_private: true,
            ..Default::default()
        };

        let res = service
            .get_user(&instance, &sample_userinfo("stranger@example.com"))
            .await;

        assert!(matches!(res, Err(Error::AccessDenied)));
    }

    #[tokio::test]
    async fn test_private_instance_allows_preprovisioned_and_updates_profile() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<LoginService>()
            .expect("Error creating LoginService.");

        let pre_user = User {
            id: 998_201,
            instance_id: 1,
            email: "invited@example.com".to_string(),
            name: String::new(),
            picture: String::new(),
            ..Default::default()
        };

        service
            .user_service
            .add_user(&pre_user)
            .await
            .expect("Failed to add pre-provisioned user");

        let instance = Instance {
            id: 1,
            is_private: true,
            ..Default::default()
        };

        let user = service
            .get_user(&instance, &sample_userinfo("invited@example.com"))
            .await
            .expect("Pre-provisioned user should be allowed to sign in");

        assert_eq!(user.id, pre_user.id);
        assert_eq!(user.name, "Alice");
        assert_eq!(user.picture, "https://example.com/alice.png");

        let reloaded = service
            .user_service
            .get_user(pre_user.id)
            .await
            .expect("Reloaded user should exist");

        assert_eq!(reloaded.name, "Alice");
        assert_eq!(reloaded.picture, "https://example.com/alice.png");
    }

    #[tokio::test]
    async fn test_public_instance_creates_unknown_user() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<LoginService>()
            .expect("Error creating LoginService.");

        let instance = Instance {
            id: 1,
            is_private: false,
            ..Default::default()
        };

        let user = service
            .get_user(&instance, &sample_userinfo("newuser@example.com"))
            .await
            .expect("Public instance should create unknown user");

        assert_eq!(user.email, "newuser@example.com");
        assert_eq!(user.name, "Alice");
    }
}
