use super::AppState;
use crate::types::{Error, Result};
use actix_web::dev::Payload;
use actix_web::web::Data;
use actix_web::{FromRequest, HttpMessage, HttpRequest};
use futures::future::LocalBoxFuture;
use std::ops::Deref;

/// Reads the state attached to the request, whether it was inserted as an
/// extension by the middleware or registered as app data.
fn state_from(req: &HttpRequest) -> Option<AppState> {
    if let Some(state) = req.extensions().get::<AppState>() {
        return Some(state.clone());
    }

    req.app_data::<Data<AppState>>()
        .map(|state| state.get_ref().clone())
}

/// An extractor for the authenticated user ID.
pub struct UserId(pub u64);

impl Deref for UserId {
    type Target = u64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromRequest for UserId {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            let state = state_from(&req)
                .ok_or_else(|| Error::Config("AppState not found in request".into()))?;

            state.get_user_id(&req).await.map(UserId)
        })
    }
}

/// An extractor for the optional authenticated user ID.
/// Returns 0 if the user is not authenticated or invalid credentials were supplied.
pub struct OptionalUserId(pub u64);

impl Deref for OptionalUserId {
    type Target = u64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromRequest for OptionalUserId {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            let state = state_from(&req)
                .ok_or_else(|| Error::Config("AppState not found in request".into()))?;

            match state.get_user_id(&req).await {
                Ok(id) => Ok(OptionalUserId(id)),
                Err(Error::MissingAuthorizationHeader)
                | Err(Error::BadAuthorizationHeader)
                | Err(Error::BadAuthToken) => Ok(OptionalUserId(0)),
                Err(e) => Err(e),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::api_token::ApiTokenService;
    use crate::services::{AppState, ContextExt};
    use actix_web::test::TestRequest;

    async fn setup() -> AppState {
        AppState::new().await.expect("Error creating app state.")
    }

    #[tokio::test]
    async fn test_api_token_authenticates_get_user_id() {
        let state = setup().await;
        let service = state
            .build::<ApiTokenService>()
            .expect("Error creating ApiTokenService.");
        let (plaintext, _token) = service
            .create(42, "service")
            .await
            .expect("Error creating a token.");

        let req = TestRequest::default()
            .app_data(Data::new(state.clone()))
            .insert_header(("Authorization", format!("Bearer {plaintext}")))
            .to_http_request();

        let user_id = state
            .get_user_id(&req)
            .await
            .expect("Error reading the user id.");

        assert_eq!(user_id, 42);
    }

    #[tokio::test]
    async fn test_api_token_optional_user_id_is_zero_without_header() {
        let state = setup().await;

        let req = TestRequest::default()
            .app_data(Data::new(state))
            .to_http_request();
        let mut payload = Payload::None;

        let user_id = OptionalUserId::from_request(&req, &mut payload)
            .await
            .expect("Error extracting the optional user id.");

        assert_eq!(*user_id, 0);
    }
}
