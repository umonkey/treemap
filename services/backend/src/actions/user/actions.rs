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
use crate::domain::user::{UserService, UserUpdate};
use crate::services::app::{RequirePermission, UserManage};
use crate::services::comment_loader::{CommentList, CommentLoader};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::Injected;
use crate::types::*;
use actix_web::{get, put, web::Json, web::Path, web::Query, HttpResponse};
use serde::Deserialize;

const DEFAULT_PAGE_SIZE: u64 = 50;
const MAX_PAGE_SIZE: u64 = 50;
const DEFAULT_HISTORY_PAGE_SIZE: u64 = 100;
const MAX_HISTORY_PAGE_SIZE: u64 = 100;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[get("")]
pub async fn get_users(
    _user: RequirePermission<UserManage>,
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
) -> Result<Json<UserList>> {
    let users = user_service.list().await?;
    let mut records = Vec::new();

    for user in users {
        let rights = iam_service.get_user_rights(user.id).await?;
        records.push(UserReadWithRights::from_domain(user, rights));
    }

    Ok(Json(UserList { users: records }))
}

#[get("/{id}")]
pub async fn get_user(
    user_service: Injected<UserService>,
    iam_service: Injected<IamService>,
    path: Path<PathInfo>,
) -> Result<Json<UserReadWithRights>> {
    let user = user_service.get_user(path.id).await?;
    let rights = iam_service.get_user_rights(path.id).await?;

    Ok(Json(UserReadWithRights::from_domain(user, rights)))
}

#[get("/{id}/heatmap")]
pub async fn get_user_heatmap(
    heatmap_service: Injected<HeatmapService>,
    path: Path<PathInfo>,
) -> Result<Json<HeatmapList>> {
    let heatmap = heatmap_service.get_user(path.id).await?;
    Ok(Json(HeatmapList { heatmap }))
}

#[get("/{id}/files")]
pub async fn get_user_files(
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    file_service: Injected<FileService>,
) -> Result<Json<FileList>> {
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
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    comment_service: Injected<CommentService>,
    loader: Injected<CommentLoader>,
) -> Result<Json<CommentList>> {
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
    path: Path<PathInfo>,
    query: Query<PaginationQuery>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let res = load_user_history(path.id, &query, &service, &loader).await?;

    Ok(Json(res))
}

async fn load_user_history(
    user_id: u64,
    query: &PaginationQuery,
    service: &JournalService,
    loader: &HistoryLoader,
) -> Result<HistoryList> {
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

    Ok(loader
        .load_list(&changes)
        .await?
        .with_next_cursor(next_cursor))
}

#[put("/{id}")]
pub async fn update_user_action(
    _user: RequirePermission<UserManage>,
    user_service: Injected<UserService>,
    path: Path<PathInfo>,
    body: Json<UserUpdate>,
) -> Result<HttpResponse> {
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

        let history_loader = state
            .build::<HistoryLoader>()
            .expect("Error building history loader.");

        let first_page = load_user_history(
            user_id,
            &PaginationQuery {
                cursor: None,
                limit: None,
            },
            &journal,
            &history_loader,
        )
        .await
        .expect("Error fetching first page of user history.");

        assert_eq!(first_page.props.len(), 100);
        assert_eq!(first_page.next_cursor.as_deref(), Some("100"));

        let second_page = load_user_history(
            user_id,
            &PaginationQuery {
                cursor: Some("100".to_string()),
                limit: None,
            },
            &journal,
            &history_loader,
        )
        .await
        .expect("Error fetching second page of user history.");

        assert_eq!(second_page.props.len(), 5);
        assert_eq!(second_page.next_cursor, None);
    }
}
