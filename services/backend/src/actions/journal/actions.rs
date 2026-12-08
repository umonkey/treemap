use super::schemas::{
    EntityHistoryPath, FieldHistoryPath, JournalEntryRead, JournalList, JournalQuery,
};
use crate::actions::pagination::{parse_u64_cursor, take_page_with_has_more, PaginationQuery};
use crate::domain::journal::{Cursor, EntityKind, JournalService};
use crate::services::app::{
    CurrentInstance, JournalRead, RequireAccess, RequirePermission, TreeRead,
};
use crate::services::history_loader::{HistoryList, HistoryLoader};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::get;
use actix_web::web::{Json, Path, Query};

const DEFAULT_LIMIT: u64 = 100;
const MAX_LIMIT: u64 = 500;

#[get("")]
pub async fn get_journal_action(
    _user: RequirePermission<JournalRead>,
    instance: CurrentInstance,
    query: Query<JournalQuery>,
    service: Injected<JournalService>,
) -> Result<Json<JournalList>> {
    let kind = match query.kind.as_deref() {
        Some(name) => EntityKind::from_name(name).ok_or_else(|| {
            Error::BadRequestMessage(format!("Unknown journal entity kind: {name}"))
        })?,
        None => EntityKind::Tree,
    };

    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    let entries = service
        .feed(instance.id, query.cursor.as_deref(), kind, limit)
        .await?;

    let next_cursor = entries
        .last()
        .map(|entry| Cursor::from_entry(entry).render());

    let entries = entries.iter().map(JournalEntryRead::from_entry).collect();

    Ok(Json(JournalList {
        entries,
        next_cursor,
    }))
}

#[get("/{entity_type}/{entity_id:\\d+}")]
pub async fn get_entity_history_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    path: Path<EntityHistoryPath>,
    query: Query<PaginationQuery>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let res = load_entity_history(
        instance.id,
        &path.entity_type,
        path.entity_id,
        None,
        &query,
        &service,
        &loader,
    )
    .await?;

    Ok(Json(res))
}

#[get("/{entity_type}/{entity_id:\\d+}/{field_name}")]
pub async fn get_field_history_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    path: Path<FieldHistoryPath>,
    query: Query<PaginationQuery>,
    service: Injected<JournalService>,
    loader: Injected<HistoryLoader>,
) -> Result<Json<HistoryList>> {
    let res = load_entity_history(
        instance.id,
        &path.entity_type,
        path.entity_id,
        Some(&path.field_name),
        &query,
        &service,
        &loader,
    )
    .await?;

    Ok(Json(res))
}

async fn load_entity_history(
    instance_id: u64,
    entity_type: &str,
    entity_id: u64,
    field_name: Option<&str>,
    query: &PaginationQuery,
    service: &JournalService,
    loader: &HistoryLoader,
) -> Result<HistoryList> {
    let kind = EntityKind::from_name(entity_type).ok_or_else(|| {
        Error::BadRequestMessage(format!("Unknown journal entity kind: {entity_type}"))
    })?;

    let offset = parse_u64_cursor(query.cursor.as_deref())?.unwrap_or(0);
    let limit = query.limit.map(|l| l.max(1));

    let mut changes = service
        .entity_history(
            instance_id,
            kind,
            entity_id,
            field_name,
            limit.map(|l| l + 1),
            Some(offset),
        )
        .await?;

    let next_cursor = match limit {
        Some(l) if take_page_with_has_more(&mut changes, l) => Some((offset + l).to_string()),
        _ => None,
    };

    let res = loader
        .load_list(&changes)
        .await?
        .with_next_cursor(next_cursor);

    Ok(res)
}

#[cfg(test)]
mod tests {
    use crate::actions::journal::journal_router;
    use crate::domain::journal::repository::JournalRepository;
    use crate::domain::journal::{Action, Change, EntityKind, JournalEntry, Source};
    use crate::services::{AppState, ContextExt};
    use actix_web::http::StatusCode;
    use actix_web::{test, web, App};
    use serde_json::Value;
    use std::sync::Arc;

    async fn setup() -> Arc<AppState> {
        let state = Arc::new(AppState::new().await.expect("Error creating app state."));

        state
            .database
            .execute_sql("DELETE FROM journal_entries", &[])
            .await
            .expect("Error clearing journal.");

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO instances (id, domain, name, email, enabled) VALUES (1, 'test.treemaps.app', 'Test', 'test@treemaps.app', 1), (2, 'other.treemaps.app', 'Other', 'other@treemaps.app', 1)",
                &[],
            )
            .await
            .expect("Error creating test instances.");

        state
            .database
            .execute_sql(
                "INSERT OR REPLACE INTO users (id, instance_id, email, name, picture) VALUES (7, 1, 'u7@example.com', 'User 7', '')",
                &[],
            )
            .await
            .expect("Error creating test user.");

        let repo = state
            .build::<JournalRepository>()
            .expect("Error creating JournalRepository.");

        let entries = [
            JournalEntry {
                id: 100,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Created,
                occurred_at: 1000,
                actor_id: 7,
                source: Source::Web,
                correlation_id: None,
                changes: vec![
                    Change::number("height", None, 4.0),
                    Change::text("notes", None, "first"),
                ],
            },
            JournalEntry {
                id: 101,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Updated,
                occurred_at: 2000,
                actor_id: 7,
                source: Source::Web,
                correlation_id: None,
                changes: vec![
                    Change::number("height", Some(4.0), 5.0),
                    Change::text("notes", Some("first"), "second"),
                ],
            },
            JournalEntry {
                id: 102,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Updated,
                occurred_at: 3000,
                actor_id: 7,
                source: Source::Web,
                correlation_id: None,
                changes: vec![Change::number("height", Some(5.0), 6.0)],
            },
            JournalEntry {
                id: 103,
                instance_id: 2,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Updated,
                occurred_at: 4000,
                actor_id: 7,
                source: Source::Web,
                correlation_id: None,
                changes: vec![Change::number("height", None, 99.0)],
            },
            JournalEntry {
                id: 104,
                instance_id: 1,
                entity_kind: EntityKind::WaterSource,
                entity_id: 88,
                action: Action::Created,
                occurred_at: 5000,
                actor_id: 7,
                source: Source::Web,
                correlation_id: None,
                changes: vec![Change::text("status", None, "working")],
            },
        ];

        for entry in &entries {
            repo.append(entry).await.expect("Error appending entry.");
        }

        state
    }

    #[actix_web::test]
    async fn test_entity_history_paginates_and_isolates_instances() {
        let state = setup().await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/journal").configure(journal_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/api/journal/tree/42?limit=2")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        let props = body["props"].as_array().expect("Missing props.");
        assert_eq!(props.len(), 2);
        assert_eq!(props[0]["name"], "height");
        assert_eq!(props[0]["value"], "6.0");
        assert_eq!(props[1]["name"], "height");
        assert_eq!(props[1]["value"], "5.0");
        assert_eq!(body["next_cursor"], "2");

        let req2 = test::TestRequest::get()
            .uri("/api/journal/tree/42?limit=2&cursor=2")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .to_request();
        let resp2 = test::call_service(&app, req2).await;
        assert_eq!(resp2.status(), StatusCode::OK);

        let body2: Value = test::read_body_json(resp2).await;
        let props2 = body2["props"].as_array().expect("Missing props.");
        assert_eq!(props2.len(), 2);
        assert_eq!(props2[0]["name"], "notes");
        assert_eq!(props2[0]["value"], "second");
        assert_eq!(props2[1]["name"], "height");
        assert_eq!(props2[1]["value"], "4.0");
        assert_eq!(body2["next_cursor"], "4");

        let other_req = test::TestRequest::get()
            .uri("/api/journal/tree/42")
            .insert_header(("Origin", "https://other.treemaps.app"))
            .to_request();
        let other_resp = test::call_service(&app, other_req).await;
        assert_eq!(other_resp.status(), StatusCode::OK);

        let other_body: Value = test::read_body_json(other_resp).await;
        let other_props = other_body["props"].as_array().expect("Missing props.");
        assert_eq!(other_props.len(), 1);
        assert_eq!(other_props[0]["value"], "99.0");

        let water_req = test::TestRequest::get()
            .uri("/api/journal/water_source/88")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .to_request();
        let water_resp = test::call_service(&app, water_req).await;
        assert_eq!(water_resp.status(), StatusCode::OK);

        let water_body: Value = test::read_body_json(water_resp).await;
        let water_props = water_body["props"].as_array().expect("Missing props.");
        assert_eq!(water_props.len(), 1);
        assert_eq!(water_props[0]["name"], "status");
        assert_eq!(water_props[0]["value"], "working");
    }

    #[actix_web::test]
    async fn test_field_history_filters_before_pagination() {
        let state = setup().await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/journal").configure(journal_router)),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/api/journal/tree/42/height?limit=2")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body: Value = test::read_body_json(resp).await;
        let props = body["props"].as_array().expect("Missing props.");
        assert_eq!(props.len(), 2);
        assert_eq!(props[0]["value"], "6.0");
        assert_eq!(props[1]["value"], "5.0");
        assert_eq!(body["next_cursor"], "2");

        let req2 = test::TestRequest::get()
            .uri("/api/journal/tree/42/height?limit=2&cursor=2")
            .insert_header(("Origin", "https://test.treemaps.app"))
            .to_request();
        let resp2 = test::call_service(&app, req2).await;
        assert_eq!(resp2.status(), StatusCode::OK);

        let body2: Value = test::read_body_json(resp2).await;
        let props2 = body2["props"].as_array().expect("Missing props.");
        assert_eq!(props2.len(), 1);
        assert_eq!(props2[0]["value"], "4.0");
        assert!(body2["next_cursor"].is_null());
    }

    #[actix_web::test]
    async fn test_entity_history_rejects_unknown_entity_type() {
        let state = setup().await;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::from(state))
                .service(web::scope("/api/journal").configure(journal_router)),
        )
        .await;

        for uri in ["/api/journal/unknown/42", "/api/journal/unknown/42/height"] {
            let req = test::TestRequest::get()
                .uri(uri)
                .insert_header(("Origin", "https://test.treemaps.app"))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        }
    }
}
