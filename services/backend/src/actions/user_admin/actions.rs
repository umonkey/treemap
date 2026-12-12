use super::schemas::{AdminUserCreate, AdminUserList, AdminUserRead, AdminUserUpdate};
use crate::domain::iam::IamService;
use crate::domain::user::{User, UserService};
use crate::services::app::{CurrentInstance, RequirePermission, UserManage};
use crate::services::Injected;
use crate::types::*;
use crate::utils::get_unique_id;
use actix_web::{get, patch, post, web::Json, web::Path, HttpResponse};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[get("")]
pub async fn get_admin_users(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
) -> Result<Json<AdminUserList>> {
    let users = user_service.list(instance.id).await?;
    let mut records = Vec::new();

    for user in users {
        let rights = iam_service.get_user_rights(user.id).await?;
        records.push(AdminUserRead::from_domain(user, rights));
    }

    Ok(Json(AdminUserList { users: records }))
}

#[post("")]
pub async fn create_admin_user(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
    body: Json<AdminUserCreate>,
) -> Result<HttpResponse> {
    let created =
        create_instance_user(&user_service, &iam_service, instance.id, body.into_inner()).await?;

    Ok(HttpResponse::Created().json(created))
}

async fn create_instance_user(
    user_service: &UserService,
    iam_service: &IamService,
    instance_id: u64,
    payload: AdminUserCreate,
) -> Result<AdminUserRead> {
    let email = payload.email.trim().to_string();

    if email.is_empty() {
        return Err(Error::BadRequestMessage("Email is required.".to_string()));
    }

    let role = payload.role.as_deref().unwrap_or("user");

    if !matches!(role, "viewer" | "user" | "editor" | "admin") {
        return Err(Error::BadRequestMessage("Invalid role.".to_string()));
    }

    match user_service.get_user_by_email(instance_id, &email).await {
        Ok(_) => return Err(Error::DuplicateRecord),
        Err(Error::UserNotFound) => {}
        Err(e) => return Err(e),
    }

    let name = payload
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            email
                .split('@')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or(&email)
                .to_string()
        });

    let user = User {
        id: get_unique_id()?,
        instance_id,
        email,
        name,
        ..Default::default()
    };

    user_service.add_user(&user).await?;
    iam_service.assign_role(user.id, role).await?;

    let rights = iam_service.get_user_rights(user.id).await?;
    Ok(AdminUserRead::from_domain(user, rights))
}

#[get("/{id}")]
pub async fn get_admin_user(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
    path: Path<PathInfo>,
) -> Result<Json<AdminUserRead>> {
    let user = user_service.get_instance_user(instance.id, path.id).await?;
    let rights = iam_service.get_user_rights(path.id).await?;

    Ok(Json(AdminUserRead::from_domain(user, rights)))
}

#[patch("/{id}")]
pub async fn update_admin_user(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    path: Path<PathInfo>,
    body: Json<AdminUserUpdate>,
) -> Result<HttpResponse> {
    user_service.get_instance_user(instance.id, path.id).await?;
    user_service
        .update_user(path.id, body.into_inner().into())
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    #[tokio::test]
    async fn test_create_instance_user_defaults_and_validation() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let user_service = state
            .build::<UserService>()
            .expect("Error building UserService.");
        let iam_service = state
            .build::<IamService>()
            .expect("Error building IamService.");

        let created = create_instance_user(
            &user_service,
            &iam_service,
            1,
            AdminUserCreate {
                email: "bob.smith@example.com".to_string(),
                name: None,
                role: None,
            },
        )
        .await
        .expect("Should create user with defaults");

        assert_eq!(created.email, "bob.smith@example.com");
        assert_eq!(created.user.name, "bob.smith");
        assert_eq!(created.roles, vec!["user"]);

        let duplicate = create_instance_user(
            &user_service,
            &iam_service,
            1,
            AdminUserCreate {
                email: "bob.smith@example.com".to_string(),
                name: Some("Bob".to_string()),
                role: Some("editor".to_string()),
            },
        )
        .await;

        assert!(matches!(duplicate, Err(Error::DuplicateRecord)));

        let invalid_role = create_instance_user(
            &user_service,
            &iam_service,
            1,
            AdminUserCreate {
                email: "other@example.com".to_string(),
                name: None,
                role: Some("superadmin".to_string()),
            },
        )
        .await;

        assert!(matches!(invalid_role, Err(Error::BadRequestMessage(_))));

        let empty_email = create_instance_user(
            &user_service,
            &iam_service,
            1,
            AdminUserCreate {
                email: "   ".to_string(),
                name: None,
                role: None,
            },
        )
        .await;

        assert!(matches!(empty_email, Err(Error::BadRequestMessage(_))));
    }
}
