use crate::domain::login::{GoogleAuthCallbackPayload, LoginService};
use crate::services::Injected;
use crate::types::Result;
use actix_web::post;
use actix_web::web::{Form, Redirect};

#[post("/google")]
pub async fn google_action(
    login_service: Injected<LoginService>,
    payload: Form<GoogleAuthCallbackPayload>,
) -> Result<Redirect> {
    let redirect = login_service
        .login_google(GoogleAuthCallbackPayload {
            access_token: payload.access_token.clone(),
            state: payload.state.clone(),
        })
        .await?;

    Ok(Redirect::to(redirect).see_other())
}
