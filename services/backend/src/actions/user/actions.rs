use super::schemas::{FileList, UserList, UserReadWithRights};
use crate::actions::file::FileRead;
use crate::actions::heatmap::HeatmapList;
use crate::actions::pagination::{
    parse_pair_cursor, parse_u64_cursor, take_page_with_has_more, PaginationQuery,
};
use crate::domain::comment::CommentService;
use crate::domain::file::FileService;
use crate::domain::heatmap::HeatmapService;
use crate::domain::iam::IamService;
use crate::domain::journal::JournalService;
use crate::domain::user::{User, UserCreate, UserService, UserUpdate};
use crate::services::app::{
    CurrentInstance, RequireAccess, RequirePermission, TreeRead, UserManage,
};
use crate::services::comment_loader::{CommentList, CommentLoader};
use crate::services::history_loader::UserHistoryList;
use crate::services::Injected;
use crate::types::*;
use crate::utils::get_unique_id;
use actix_web::{get, patch, post, web::Json, web::Path, web::Query, HttpResponse};
use serde::Deserialize;

const DEFAULT_PAGE_SIZE: u64 = 50;
const MAX_PAGE_SIZE: u64 = 50;
const DEFAULT_HISTORY_PAGE_SIZE: u64 = 100;
const MAX_HISTORY_PAGE_SIZE: u64 = 100;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

async fn require_instance_user(
    user_service: &UserService,
    user_id: u64,
    instance_id: u64,
) -> Result<User> {
    let user = user_service.get_user(user_id).await?;

    if user.instance_id != instance_id {
        return Err(Error::UserNotFound);
    }

    Ok(user)
}

#[get("")]
pub async fn get_users(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
) -> Result<Json<UserList>> {
    let users = user_service.list(instance.id).await?;
    let mut records = Vec::new();

    for user in users {
        let rights = iam_service.get_user_rights(user.id).await?;
        records.push(UserReadWithRights::from_domain(user, rights));
    }

    Ok(Json(UserList { users: records }))
}

#[post("")]
pub async fn create_user_action(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
    body: Json<UserCreate>,
) -> Result<HttpResponse> {
    let created =
        create_instance_user(&user_service, &iam_service, instance.id, body.into_inner()).await?;

    Ok(HttpResponse::Created().json(created))
}

async fn create_instance_user(
    user_service: &UserService,
    iam_service: &IamService,
    instance_id: u64,
    payload: UserCreate,
) -> Result<UserReadWithRights> {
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
    Ok(UserReadWithRights::from_domain(user, rights))
}

#[get("/{id}")]
pub async fn get_user(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
    path: Path<PathInfo>,
) -> Result<Json<UserReadWithRights>> {
    let user = require_instance_user(&user_service, path.id, instance.id).await?;
    let rights = iam_service.get_user_rights(path.id).await?;

    Ok(Json(UserReadWithRights::from_domain(user, rights)))
}

#[get("/{id}/heatmap")]
pub async fn get_user_heatmap(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    heatmap_service: Injected<HeatmapService>,
    path: Path<PathInfo>,
) -> Result<Json<HeatmapList>> {
    require_instance_user(&user_service, path.id, instance.id).await?;
    let heatmap = heatmap_service.get_user(path.id).await?;
    Ok(Json(HeatmapList { heatmap }))
}

#[get("/{id}/files")]
pub async fn get_user_files(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    file_service: Injected<FileService>,
) -> Result<Json<FileList>> {
    require_instance_user(&user_service, path.id, instance.id).await?;
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut items = file_service
        .list_by_user(path.id, cursor, limit + 1)
        .await?;
    let has_more = take_page_with_has_more(&mut items, limit);
    let next_cursor = if has_more {
        items
            .last()
            .map(|details| format!("{}:{}", details.file.created_at, details.file.id))
    } else {
        None
    };

    let base_url = file_service.base_url();
    let files = items
        .iter()
        .map(|details| FileRead::from_file_details(details, base_url))
        .collect();

    Ok(Json(FileList { files, next_cursor }))
}

#[get("/{id}/comments")]
pub async fn get_user_comments(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    comment_service: Injected<CommentService>,
    loader: Injected<CommentLoader>,
) -> Result<Json<CommentList>> {
    require_instance_user(&user_service, path.id, instance.id).await?;
    let cursor = parse_pair_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE);
    let mut comments = comment_service
        .get_by_author(path.id, cursor, limit + 1)
        .await?;
    let has_more = take_page_with_has_more(&mut comments, limit);
    let next_cursor = if has_more {
        comments
            .last()
            .map(|comment| format!("{}:{}", comment.added_at, comment.id))
    } else {
        None
    };

    let res = loader.load(&comments).await?.with_next_cursor(next_cursor);

    Ok(Json(res))
}

#[get("/{id}/history")]
pub async fn get_user_history(
    _access: RequireAccess<TreeRead>,
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    service: Injected<JournalService>,
) -> Result<Json<UserHistoryList>> {
    let res = load_user_history(path.id, &query, &service).await?;

    Ok(Json(res))
}

async fn load_user_history(
    user_id: u64,
    query: &PaginationQuery,
    service: &JournalService,
) -> Result<UserHistoryList> {
    let offset = parse_u64_cursor(query.cursor.as_deref())?.unwrap_or(0);
    let limit = query.clamped_limit(DEFAULT_HISTORY_PAGE_SIZE, MAX_HISTORY_PAGE_SIZE);

    let mut changes = service
        .user_history(user_id, Some(limit + 1), Some(offset))
        .await?;

    let next_cursor = if take_page_with_has_more(&mut changes, limit) {
        Some((offset + limit).to_string())
    } else {
        None
    };

    Ok(UserHistoryList::from_changes(&changes).with_next_cursor(next_cursor))
}

#[patch("/{id}")]
pub async fn update_user_action(
    _user: RequirePermission<UserManage>,
    instance: CurrentInstance,
    user_service: Injected<UserService>,
    path: Path<PathInfo>,
    body: Json<UserUpdate>,
) -> Result<HttpResponse> {
    require_instance_user(&user_service, path.id, instance.id).await?;
    user_service.update_user(path.id, body.into_inner()).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::journal::{Action, Change, EntityKind};
    use crate::services::{AppState, ContextExt};

    #[tokio::test]
    async fn test_get_user_history_defaults_to_100_items_and_paginates() {
        let state = AppState::new().await.expect("Error creating app state.");
        let user_id = 999_001;

        let journal = state
            .build::<JournalService>()
            .expect("Error building journal service.");

        for idx in 0..105 {
            journal
                .record(
                    EntityKind::Tree,
                    idx + 1,
                    Action::Updated,
                    user_id,
                    None,
                    vec![Change::number("height", None, (idx + 1) as f64)],
                )
                .await
                .expect("Error recording journal change.");
        }

        let first_page = load_user_history(
            user_id,
            &PaginationQuery {
                cursor: None,
                limit: None,
            },
            &journal,
        )
        .await
        .expect("Error fetching first page of user history.");

        assert_eq!(first_page.props.len(), 100);
        assert_eq!(first_page.next_cursor.as_deref(), Some("100"));
        assert_eq!(first_page.props[0].entity_type, "tree");

        let first_id: u64 = first_page.props[0]
            .entity_id
            .parse()
            .expect("Expected numeric entity_id.");

        assert!((1..=105).contains(&first_id));

        let json = serde_json::to_value(&first_page).expect("Error serializing user history.");

        let first_json = json
            .get("props")
            .and_then(|props| props.get(0))
            .expect("Expected first user history item.");

        assert_eq!(
            first_json.get("entity_type"),
            Some(&serde_json::json!("tree"))
        );
        assert!(first_json.get("entity_id").is_some());
        assert!(first_json.get("added_by").is_none());

        let second_page = load_user_history(
            user_id,
            &PaginationQuery {
                cursor: Some("100".to_string()),
                limit: None,
            },
            &journal,
        )
        .await
        .expect("Error fetching second page of user history.");

        assert_eq!(second_page.props.len(), 5);
        assert_eq!(second_page.next_cursor, None);
    }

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
            UserCreate {
                email: "bob.smith@example.com".to_string(),
                name: None,
                role: None,
            },
        )
        .await
        .expect("Should create user with defaults");

        assert_eq!(created.user.email, "bob.smith@example.com");
        assert_eq!(created.user.name, "bob.smith");
        assert_eq!(created.roles, vec!["user"]);

        let duplicate = create_instance_user(
            &user_service,
            &iam_service,
            1,
            UserCreate {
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
            UserCreate {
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
            UserCreate {
                email: "   ".to_string(),
                name: None,
                role: None,
            },
        )
        .await;

        assert!(matches!(empty_email, Err(Error::BadRequestMessage(_))));
    }
}
