use super::{CurrentInstance, Injected, OptionalUserId, UserId};
use crate::domain::iam::IamService;
use crate::types::{Error, Result};
use actix_web::dev::Payload;
use actix_web::{FromRequest, HttpRequest};
use futures::future::LocalBoxFuture;
use std::marker::PhantomData;
use std::ops::Deref;

/// A trait for defining permissions.
pub trait Permission {
    const NAME: &'static str;
}

/// An extractor that requires a specific permission.
pub struct RequirePermission<P: Permission>(pub u64, PhantomData<P>);

impl<P: Permission> Deref for RequirePermission<P> {
    type Target = u64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<P: Permission + 'static> FromRequest for RequirePermission<P> {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let req = req.clone();

        let user_id_fut = UserId::from_request(&req, payload);
        let iam_service_fut = Injected::<IamService>::from_request(&req, payload);

        Box::pin(async move {
            let user_id = user_id_fut.await?;
            let iam_service = iam_service_fut.await?;

            iam_service.require_permission(*user_id, P::NAME).await?;

            Ok(RequirePermission(*user_id, PhantomData))
        })
    }
}

/// An extractor that requires a specific permission, allowing unauthenticated
/// guests on public instances if the `viewer` role holds the permission.
pub struct RequireAccess<P: Permission>(pub u64, PhantomData<P>);

impl<P: Permission> Deref for RequireAccess<P> {
    type Target = u64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<P: Permission + 'static> FromRequest for RequireAccess<P> {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        let req = req.clone();

        let instance_fut = CurrentInstance::from_request(&req, payload);
        let user_id_fut = OptionalUserId::from_request(&req, payload);
        let iam_service_fut = Injected::<IamService>::from_request(&req, payload);

        Box::pin(async move {
            let instance = instance_fut.await?;
            let user_id = user_id_fut.await?;
            let iam_service = iam_service_fut.await?;

            if *user_id != 0 {
                iam_service.require_permission(*user_id, P::NAME).await?;
                return Ok(RequireAccess(*user_id, PhantomData));
            }

            if instance.is_private {
                return Err(Error::MissingAuthorizationHeader);
            }

            if iam_service.role_has_permission("viewer", P::NAME).await? {
                Ok(RequireAccess(0, PhantomData))
            } else {
                Err(Error::MissingAuthorizationHeader)
            }
        })
    }
}

// Define permissions here or in respective domains.
pub struct AlertCreate;
impl Permission for AlertCreate {
    const NAME: &'static str = "alert:create";
}

pub struct AlertManage;
impl Permission for AlertManage {
    const NAME: &'static str = "alert:manage";
}

pub struct CommentCreate;
impl Permission for CommentCreate {
    const NAME: &'static str = "comment:create";
}

pub struct InstanceManage;
impl Permission for InstanceManage {
    const NAME: &'static str = "instance:manage";
}

pub struct JournalRead;
impl Permission for JournalRead {
    const NAME: &'static str = "journal:read";
}

pub struct PanoEdit;
impl Permission for PanoEdit {
    const NAME: &'static str = "pano:edit";
}

pub struct PhotoCreate;
impl Permission for PhotoCreate {
    const NAME: &'static str = "photo:create";
}

pub struct PhotoManage;
impl Permission for PhotoManage {
    const NAME: &'static str = "photo:manage";
}

pub struct PhotoRead;
impl Permission for PhotoRead {
    const NAME: &'static str = "photo:read";
}

// The backend does not gate a handler on `photo:read`: tree reads are public
// and the frontend applies the permission to hide the Photos tab. Keep the
// marker constructed so the type is not dead code.
const _: () = {
    let _ = PhotoRead;
};

pub struct UserManage;
impl Permission for UserManage {
    const NAME: &'static str = "user:manage";
}

pub struct WaterManage;
impl Permission for WaterManage {
    const NAME: &'static str = "water:manage";
}

pub struct SpeciesManage;
impl Permission for SpeciesManage {
    const NAME: &'static str = "species:manage";
}

pub struct TreeCreate;
impl Permission for TreeCreate {
    const NAME: &'static str = "tree:create";
}

pub struct TreeDelete;
impl Permission for TreeDelete {
    const NAME: &'static str = "tree:delete";
}

pub struct TreeRead;
impl Permission for TreeRead {
    const NAME: &'static str = "tree:read";
}

pub struct TreeTag;
impl Permission for TreeTag {
    const NAME: &'static str = "tree:tag";
}

// `RequireAccess` and `TreeRead` are consumed by downstream handler scopes.
const _: () = {
    let _ = TreeRead;
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api_token::ApiTokenService;
    use crate::infra::database::Value;
    use crate::services::{AppState, Context, ContextExt};
    use actix_web::test::TestRequest;
    use actix_web::web::Data;

    async fn setup() -> AppState {
        AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.")
    }

    async fn seed_instance(state: &AppState, instance_id: u64, domain: &str, is_private: bool) {
        state
            .database()
            .execute_sql(
                "INSERT INTO instances (id, domain, name, description, email, enabled, is_private) VALUES (?, ?, ?, ?, ?, 1, ?)",
                &[
                    Value::from(instance_id as i64),
                    Value::from(domain.to_string()),
                    Value::from(format!("Instance {instance_id}")),
                    Value::from("Test instance".to_string()),
                    Value::from("admin@example.com".to_string()),
                    Value::from(if is_private { 1 } else { 0 }),
                ],
            )
            .await
            .expect("Error inserting instance.");
    }

    async fn seed_user_with_role(
        state: &AppState,
        instance_id: u64,
        user_id: u64,
        email: &str,
        role_id: &str,
    ) -> String {
        state
            .database()
            .execute_sql(
                "INSERT OR IGNORE INTO roles (id) VALUES (?)",
                &[Value::from(role_id.to_string())],
            )
            .await
            .expect("Error inserting role.");

        state
            .database()
            .execute_sql(
                "INSERT INTO users (id, instance_id, email, name, picture) VALUES (?, ?, ?, ?, ?)",
                &[
                    Value::from(user_id as i64),
                    Value::from(instance_id as i64),
                    Value::from(email.to_string()),
                    Value::from("Test User".to_string()),
                    Value::from(String::new()),
                ],
            )
            .await
            .expect("Error inserting user.");

        state
            .database()
            .execute_sql(
                "INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)",
                &[
                    Value::from(user_id as i64),
                    Value::from(role_id.to_string()),
                ],
            )
            .await
            .expect("Error assigning role.");

        let tokens = state
            .build::<ApiTokenService>()
            .expect("Error creating ApiTokenService.");

        let (plaintext, _token) = tokens
            .create(user_id, "test")
            .await
            .expect("Error creating API token.");

        plaintext
    }

    #[tokio::test]
    async fn test_require_access_public_instance_allows_unauthenticated_viewer() {
        let state = setup().await;
        seed_instance(&state, 10, "public.example.com", false).await;

        let req = TestRequest::default()
            .app_data(Data::new(state))
            .insert_header(("Origin", "https://public.example.com"))
            .to_http_request();

        let mut payload = Payload::None;

        let access = RequireAccess::<TreeRead>::from_request(&req, &mut payload)
            .await
            .expect("Public instance should allow unauthenticated viewer.");

        assert_eq!(*access, 0);
    }

    #[tokio::test]
    async fn test_require_access_private_instance_rejects_unauthenticated() {
        let state = setup().await;
        seed_instance(&state, 10, "private.example.com", true).await;

        let req = TestRequest::default()
            .app_data(Data::new(state))
            .insert_header(("Origin", "https://private.example.com"))
            .to_http_request();

        let mut payload = Payload::None;

        let err = RequireAccess::<TreeRead>::from_request(&req, &mut payload)
            .await
            .err()
            .expect("Private instance should reject unauthenticated request.");

        assert!(matches!(err, Error::MissingAuthorizationHeader));
    }

    #[tokio::test]
    async fn test_require_access_private_instance_rejects_nobody_role() {
        let state = setup().await;
        seed_instance(&state, 10, "private.example.com", true).await;
        let token = seed_user_with_role(&state, 10, 101, "nobody@example.com", "nobody").await;

        let req = TestRequest::default()
            .app_data(Data::new(state))
            .insert_header(("Origin", "https://private.example.com"))
            .insert_header(("Authorization", format!("Bearer {token}")))
            .to_http_request();

        let mut payload = Payload::None;

        let err = RequireAccess::<TreeRead>::from_request(&req, &mut payload)
            .await
            .err()
            .expect("User with nobody role should be denied.");

        assert!(matches!(err, Error::AccessDenied));
    }

    #[tokio::test]
    async fn test_require_access_private_instance_allows_user_with_tree_read() {
        let state = setup().await;
        seed_instance(&state, 10, "private.example.com", true).await;
        let token = seed_user_with_role(&state, 10, 102, "user@example.com", "user").await;

        let req = TestRequest::default()
            .app_data(Data::new(state))
            .insert_header(("Origin", "https://private.example.com"))
            .insert_header(("Authorization", format!("Bearer {token}")))
            .to_http_request();

        let mut payload = Payload::None;

        let access = RequireAccess::<TreeRead>::from_request(&req, &mut payload)
            .await
            .expect("User with tree:read should be allowed.");

        assert_eq!(*access, 102);
    }
}
