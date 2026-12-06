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
