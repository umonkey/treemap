use super::schemas::{SetTagPayload, TagValueList, TreeIdList, TreeTagList, TreeTagRead};
use super::PathInfo;
use crate::actions::pagination::{parse_u64_cursor, take_page_with_has_more, PaginationQuery};
use crate::domain::tag::TreeTagService;
use crate::domain::tree::TreeService;
use crate::services::app::{CurrentInstance, RequireAccess, RequirePermission, TreeRead, TreeTag};
use crate::services::Injected;
use crate::types::Result;
use actix_web::web::{Json, Path, Query};
use actix_web::{delete, get, put, HttpResponse};
use serde::Deserialize;

const DEFAULT_TAG_PAGE_SIZE: u64 = 1000;
const MAX_TAG_PAGE_SIZE: u64 = 5000;

#[derive(Debug, Deserialize)]
pub struct TagPath {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct TagKeyPath {
    pub key: String,
}

#[get("/{id:\\d+}/tags")]
pub async fn get_tree_tags_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    path: Path<PathInfo>,
    tree_service: Injected<TreeService>,
    service: Injected<TreeTagService>,
) -> Result<Json<TreeTagList>> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    let tags = service.list(path.id).await?;

    Ok(Json(TreeTagList::from_tags(&tags)))
}

#[get("/tags/{key}")]
pub async fn get_tag_values_action(
    _access: RequireAccess<TreeRead>,
    path: Path<TagKeyPath>,
    query: Query<PaginationQuery>,
    service: Injected<TreeTagService>,
) -> Result<Json<TagValueList>> {
    tag_values(&path.key, &query, &service).await
}

async fn tag_values(
    key: &str,
    query: &PaginationQuery,
    service: &TreeTagService,
) -> Result<Json<TagValueList>> {
    let after = parse_u64_cursor(query.cursor.as_deref())?.unwrap_or(0);
    let limit = query.clamped_limit(DEFAULT_TAG_PAGE_SIZE, MAX_TAG_PAGE_SIZE);
    let mut values = service.list_values(key, after, limit + 1).await?;

    let next = if take_page_with_has_more(&mut values, limit) {
        values.last().map(|(tree_id, _)| *tree_id)
    } else {
        None
    };

    Ok(Json(TagValueList::from_values(&values, next)))
}

#[get("/without-tag/{key}")]
pub async fn get_untagged_action(
    _access: RequireAccess<TreeRead>,
    path: Path<TagKeyPath>,
    query: Query<PaginationQuery>,
    service: Injected<TreeTagService>,
) -> Result<Json<TreeIdList>> {
    untagged(&path.key, &query, &service).await
}

async fn untagged(
    key: &str,
    query: &PaginationQuery,
    service: &TreeTagService,
) -> Result<Json<TreeIdList>> {
    let after = parse_u64_cursor(query.cursor.as_deref())?.unwrap_or(0);
    let limit = query.clamped_limit(DEFAULT_TAG_PAGE_SIZE, MAX_TAG_PAGE_SIZE);
    let mut ids = service.list_untagged(key, after, limit + 1).await?;

    let next = if take_page_with_has_more(&mut ids, limit) {
        ids.last().copied()
    } else {
        None
    };

    Ok(Json(TreeIdList::from_ids(&ids, next)))
}

#[put("/{id:\\d+}/tags/{name}")]
pub async fn set_tree_tag_action(
    _user: RequirePermission<TreeTag>,
    instance: CurrentInstance,
    path: Path<TagPath>,
    payload: Json<SetTagPayload>,
    tree_service: Injected<TreeService>,
    service: Injected<TreeTagService>,
) -> Result<Json<TreeTagRead>> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    let tag = service
        .set(path.id, &path.name, &payload.value, *_user)
        .await?;

    Ok(Json(TreeTagRead::from(&tag)))
}

#[delete("/{id:\\d+}/tags/{name}")]
pub async fn delete_tree_tag_action(
    _user: RequirePermission<TreeTag>,
    instance: CurrentInstance,
    path: Path<TagPath>,
    tree_service: Injected<TreeService>,
    service: Injected<TreeTagService>,
) -> Result<HttpResponse> {
    tree_service
        .get_tree_for_instance(path.id, instance.id)
        .await?;

    service.remove(path.id, &path.name).await?;

    Ok(HttpResponse::NoContent().finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> (AppState, TreeTagService) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = state
            .build::<TreeTagService>()
            .expect("Error creating TreeTagService");

        (state, service)
    }

    async fn insert_tree(state: &AppState, id: u64) {
        state
            .database
            .execute_sql(
                "INSERT INTO trees (id, lat, lon, species, state, added_at, updated_at, updated_by, added_by) VALUES (?, 40.0, 44.0, 'Birch', 'alive', 0, 0, 1, 1)",
                &[crate::infra::database::Value::from(id)],
            )
            .await
            .expect("Error inserting a tree.");
    }

    #[tokio::test]
    async fn test_get_tag_values_action_pages() {
        let (state, service) = setup().await;

        for id in 1..=3 {
            insert_tree(&state, id).await;

            service
                .set(id, "osm:id", &(id * 100).to_string(), 1)
                .await
                .expect("Error setting tag.");
        }

        let first = tag_values(
            "osm:id",
            &PaginationQuery {
                cursor: None,
                limit: Some(2),
            },
            &service,
        )
        .await
        .expect("Error listing tag values.")
        .into_inner();

        assert_eq!(first.tags.len(), 2);
        assert_eq!(first.tags[0].tree_id, "1");
        assert_eq!(first.tags[0].value, "100");
        assert_eq!(first.tags[1].tree_id, "2");
        assert_eq!(first.next_cursor, Some("2".to_string()));

        let second = tag_values(
            "osm:id",
            &PaginationQuery {
                cursor: Some("2".to_string()),
                limit: Some(2),
            },
            &service,
        )
        .await
        .expect("Error listing tag values.")
        .into_inner();

        assert_eq!(second.tags.len(), 1);
        assert_eq!(second.tags[0].tree_id, "3");
        assert_eq!(second.next_cursor, None);
    }

    #[tokio::test]
    async fn test_get_tag_values_rejects_malformed_cursor() {
        let (_state, service) = setup().await;

        let err = tag_values(
            "osm:id",
            &PaginationQuery {
                cursor: Some("not-a-number".to_string()),
                limit: Some(2),
            },
            &service,
        )
        .await
        .expect_err("Malformed cursor should fail.");

        assert!(matches!(err, crate::types::Error::BadRequestMessage(_)));
    }

    #[tokio::test]
    async fn test_get_untagged_action_excludes_tagged_trees() {
        let (state, service) = setup().await;

        for id in 1..=4 {
            insert_tree(&state, id).await;
        }

        service
            .set(2, "osm:id", "200", 1)
            .await
            .expect("Error setting tag.");

        service
            .set(4, "osm:id", "400", 1)
            .await
            .expect("Error setting tag.");

        let result = untagged(
            "osm:id",
            &PaginationQuery {
                cursor: None,
                limit: Some(10),
            },
            &service,
        )
        .await
        .expect("Error listing untagged trees.")
        .into_inner();

        assert_eq!(result.ids, vec!["1", "3"]);
        assert_eq!(result.next_cursor, None);
    }
}
