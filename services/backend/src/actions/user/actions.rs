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
    let offset = parse_u64_cursor(query.cursor.as_deref())?.unwrap_or(0);
    let limit = query.limit.map(|l| l.max(1));
    let mut changes = service
        .user_history(path.id, limit.map(|l| l + 1), Some(offset))
        .await?;

    let next_cursor = match limit {
        Some(l) if take_page_with_has_more(&mut changes, l) => Some((offset + l).to_string()),
        _ => None,
    };

    let res = loader
        .load_list(&changes)
        .await?
        .with_next_cursor(next_cursor);

    Ok(Json(res))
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
