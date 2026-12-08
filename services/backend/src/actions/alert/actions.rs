use super::schemas::{AddAlertPayload, AlertHistoryQuery, AlertRead, UpdateAlertPayload};
use crate::domain::alert::{Alert, AlertRepository, AlertService};
use crate::domain::comment::{CommentEntity, CommentRepository};
use crate::domain::iam::IamService;
use crate::domain::journal::{EntityKind, JournalService};
use crate::domain::media::{MediaEntity, MediaService};
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::alert_loader::{AlertFull, AlertList, AlertLoader};
use crate::services::app::{
    AlertCreate, AlertManage, CurrentInstance, OptionalUserId, RequireAccess, RequirePermission,
    TreeRead, UserId,
};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::{AppState, ContextExt, Injected};
use crate::types::{Error, Result};
use actix_web::web::{Data, Json, Path, Query};
use actix_web::{get, patch, post, HttpResponse};
use serde::Deserialize;

/// Maximum number of alerts returned by the admin review list.
const RECENT_ALERTS_LIMIT: u64 = 100;

#[derive(Debug, Deserialize)]
pub struct PathInfo {
    pub id: u64,
}

#[post("")]
pub async fn add_alert_action(
    instance: CurrentInstance,
    user_id: RequirePermission<AlertCreate>,
    payload: Json<AddAlertPayload>,
    service: Injected<MediaService>,
) -> Result<Json<AlertRead>> {
    let alert = service
        .create_alert(
            instance.id,
            *user_id,
            payload.lat,
            payload.lon,
            payload.description.clone(),
            payload.files.clone(),
        )
        .await?;

    // The permission extractor already proved the creator holds `alert:create`.
    Ok(Json(AlertRead::from_domain(
        &alert,
        true,
        payload.files.len() as u64,
        0,
    )))
}

#[get("")]
pub async fn list_alerts_action(
    instance: CurrentInstance,
    _user: RequirePermission<AlertManage>,
    alerts: Injected<AlertRepository>,
    loader: Injected<AlertLoader>,
) -> Result<Json<AlertList>> {
    let recent = alerts.get_recent(instance.id, RECENT_ALERTS_LIMIT).await?;

    Ok(Json(loader.load(&recent).await?))
}

#[get("/{id:\\d+}/full")]
pub async fn get_alert_full_action(
    instance: CurrentInstance,
    _user: RequirePermission<AlertManage>,
    path: Path<PathInfo>,
    alerts: Injected<AlertRepository>,
    loader: Injected<AlertLoader>,
) -> Result<Json<AlertFull>> {
    let alert = alerts.get(path.id).await?.ok_or(Error::AlertNotFound)?;

    if alert.instance_id != instance.id {
        return Err(Error::AlertNotFound);
    }

    Ok(Json(loader.load_one(&alert).await?))
}

#[get("/active.geojson")]
pub async fn get_active_alerts_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    alerts: Injected<AlertRepository>,
) -> Result<HttpResponse> {
    let active_alerts = alerts.get_active(instance.id, 7).await?;
    Ok(crate::responders::geo_json::respond_with_alerts(
        &active_alerts,
        7,
    ))
}

#[get("/{id:\\d+}")]
pub async fn get_alert_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    user_id: OptionalUserId,
    path: Path<PathInfo>,
    state: Data<AppState>,
) -> Result<Json<AlertRead>> {
    let alerts = state.build::<AlertRepository>()?;
    let iam = state.build::<IamService>()?;
    let alert = alerts.get(path.id).await?.ok_or(Error::AlertNotFound)?;

    if alert.instance_id != instance.id {
        return Err(Error::AlertNotFound);
    }

    let editable = if *user_id == 0 {
        false
    } else {
        let rights = iam.get_user_rights(*user_id).await?;
        alert.is_editable(*user_id, &rights)
    };

    build_alert_read(&alert, instance.id, editable, &state)
        .await
        .map(Json)
}

#[get("/{id:\\d+}/history")]
pub async fn get_alert_history_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    query: Query<AlertHistoryQuery>,
    alerts: Injected<AlertRepository>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let alert = alerts.get(path.id).await?.ok_or(Error::AlertNotFound)?;

    if alert.instance_id != instance.id {
        return Err(Error::AlertNotFound);
    }

    let limit = query.limit.map(|limit| limit.max(1));
    let changes = service
        .entity_history(instance.id, EntityKind::Alert, alert.id, None, limit, None)
        .await?;
    let res = loader.load_list(&changes).await?;

    Ok(Json(res))
}

#[patch("/{id:\\d+}")]
pub async fn update_alert_action(
    instance: CurrentInstance,
    user_id: UserId,
    path: Path<PathInfo>,
    payload: Json<UpdateAlertPayload>,
    service: Injected<AlertService>,
    state: Data<AppState>,
) -> Result<Json<AlertRead>> {
    let alert = service
        .update_description(instance.id, path.id, *user_id, &payload.description)
        .await?;

    build_alert_read(&alert, instance.id, true, &state)
        .await
        .map(Json)
}

async fn build_alert_read(
    alert: &Alert,
    instance_id: u64,
    editable: bool,
    state: &AppState,
) -> Result<AlertRead> {
    let media = state.build::<MediaService>()?;
    let comments = state.build::<CommentRepository>()?;
    let base_url = get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/");
    let photo_count = media
        .list_files(instance_id, MediaEntity::Alert, alert.id, &base_url)
        .await?
        .len() as u64;
    let comment_count = comments
        .count_by_entity(CommentEntity::Alert, alert.id)
        .await?;

    Ok(AlertRead::from_domain(
        alert,
        editable,
        photo_count,
        comment_count,
    ))
}

#[cfg(test)]
mod tests {
    use crate::actions::alert::alert_router;
    use crate::domain::alert::AlertService;
    use crate::domain::api_token::ApiTokenService;
    use crate::domain::comment::{CommentEntity, CommentService};
    use crate::domain::file::{File, FileKind, FileRepository, FileStatus};
    use crate::domain::media::MediaService;
    use crate::services::{AppState, ContextExt};
    use actix_web::http::StatusCode;
    use actix_web::test;
    use actix_web::web;
    use actix_web::App;
    use serde_json::Value;
    use std::sync::Arc;

    async fn setup() -> (Arc<AppState>, String) {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));

        for table in [
            "journal_entries",
            "comments",
            "media",
            "chatbot_alerts",
            "files",
            "user_roles",
            "role_permissions",
            "roles",
            "permissions",
            "api_tokens",
            "users",
        ] {
            state
                .database
                .execute_sql(&format!("DELETE FROM {table}"), &[])
                .await
                .expect("Error clearing table.");
        }

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled, is_private) VALUES (1, 'test.treemaps.app', 'Test', 'test@treemaps.app', 1, 0)",
                &[],
            )
            .await
            .expect("Error inserting instance.");

        state
            .database
            .execute_sql(
                "INSERT INTO users (id, instance_id, email, name, picture) VALUES (1, 1, 'user1@example.com', 'User 1', '')",
                &[],
            )
            .await
            .expect("Error inserting user.");

        state
            .database
            .execute_sql(
                "INSERT INTO permissions (id) VALUES ('tree:read'), ('alert:create')",
                &[],
            )
            .await
            .expect("Error inserting permissions.");

        state
            .database
            .execute_sql("INSERT INTO roles (id) VALUES ('user')", &[])
            .await
            .expect("Error inserting role.");

        state
            .database
            .execute_sql(
                "INSERT INTO role_permissions (role_id, permission_id) VALUES ('user', 'tree:read'), ('user', 'alert:create')",
                &[],
            )
            .await
            .expect("Error inserting role permissions.");

        state
            .database
            .execute_sql(
                "INSERT INTO user_roles (user_id, role_id) VALUES (1, 'user')",
                &[],
            )
            .await
            .expect("Error inserting user role.");

        let tokens = state
            .build::<ApiTokenService>()
            .expect("Error building ApiTokenService.");
        let (token, _) = tokens
            .create(1, "test")
            .await
            .expect("Error creating API token.");

        (state, token)
    }

    #[tokio::test]
    async fn test_get_alert_counts_and_history() {
        let (state, token) = setup().await;

        let files = state
            .build::<FileRepository>()
            .expect("Error building FileRepository.");
        files
            .add(&File {
                id: 501,
                instance_id: 1,
                kind: FileKind::Photo,
                status: FileStatus::Ready,
                is_visible: true,
                created_by: 1,
                ..Default::default()
            })
            .await
            .expect("Error adding file.");

        let media = state
            .build::<MediaService>()
            .expect("Error building MediaService.");
        let alert = media
            .create_alert(
                1,
                1,
                40.18,
                44.51,
                "Initial alert".to_string(),
                vec!["501".to_string()],
            )
            .await
            .expect("Error creating alert.");

        let comments = state
            .build::<CommentService>()
            .expect("Error building CommentService.");
        comments
            .add_comment(1, CommentEntity::Alert, alert.id, Some(1), "First comment")
            .await
            .expect("Error adding comment.");

        let alerts = state
            .build::<AlertService>()
            .expect("Error building AlertService.");
        alerts
            .update_description(1, alert.id, 1, "Updated alert")
            .await
            .expect("Error updating alert.");

        let app = test::init_service(
            App::new()
                .app_data(web::Data::new((*state).clone()))
                .service(web::scope("/api/alerts").configure(alert_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri(&format!("/api/alerts/{}", alert.id))
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", format!("Bearer {token}")))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        assert_eq!(body["photo_count"], 1);
        assert_eq!(body["comment_count"], 1);
        assert_eq!(body["description"], "Updated alert");

        let req = test::TestRequest::get()
            .uri(&format!("/api/alerts/{}/history", alert.id))
            .insert_header(("Origin", "https://test.treemaps.app"))
            .insert_header(("Authorization", format!("Bearer {token}")))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let history: Value = test::read_body_json(resp).await;
        let props = history["props"]
            .as_array()
            .expect("Expected history props array.");
        assert_eq!(props.len(), 4);
        assert_eq!(props[0]["name"], "description");
        assert_eq!(props[0]["value"], "Updated alert");
    }
}
