use super::schemas::MeRead;
use crate::domain::iam::IamService;
use crate::domain::user::UserService;
use crate::services::app::{CurrentInstance, UserId};
use crate::services::Injected;
use crate::types::*;
use actix_web::get;
use actix_web::web::Json;

#[get("")]
pub async fn get_me_action(
    instance: CurrentInstance,
    user_id: UserId,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
) -> Result<Json<MeRead>> {
    let user = user_service
        .get_instance_user(instance.id, *user_id)
        .await?;

    let rights = iam_service.get_user_rights(*user_id).await?;

    Ok(Json(MeRead::from_domain(user, rights)))
}
