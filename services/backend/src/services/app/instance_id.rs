use super::user_id::state_from;
use super::ContextExt;
use crate::domain::instance::models::Instance;
use crate::domain::instance::InstanceService;
use crate::types::{Error, Result};
use crate::utils::get_request_domain;
use actix_web::dev::Payload;
use actix_web::{FromRequest, HttpRequest};
use futures::future::LocalBoxFuture;
use std::ops::Deref;

/// An extractor for the validated instance resolved from the request domain.
pub struct CurrentInstance(pub Instance);

impl Deref for CurrentInstance {
    type Target = Instance;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromRequest for CurrentInstance {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let req = req.clone();

        Box::pin(async move {
            let state = state_from(&req)
                .ok_or_else(|| Error::Config("AppState not found in request".into()))?;

            let domain = get_request_domain(&req)?;
            let instances = state.build::<InstanceService>()?;
            let instance = instances.validate_instance(&domain).await?;

            Ok(CurrentInstance(instance))
        })
    }
}
