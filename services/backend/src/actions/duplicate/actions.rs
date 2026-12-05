use crate::domain::tree::{DuplicatesResponse, TreeRepository, TreeService};
use crate::services::app::{CurrentInstance, RequirePermission, TreeDelete};
use crate::services::tree_merger::{TreeMergerService, DEFAULT_PROXIMITY_METERS};
use crate::services::Injected;
use crate::types::{Error, Result};
use actix_web::get;
use actix_web::post;
use actix_web::web::Json;
use actix_web::HttpResponse;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
pub struct MergeDuplicatesPayload {
    pub src: String,
    pub dst: String,
}

#[get("")]
pub async fn get_duplicates_action(
    _user: RequirePermission<TreeDelete>,
    instance: CurrentInstance,
    trees: Injected<TreeRepository>,
    merger: Injected<TreeMergerService>,
) -> Result<Json<DuplicatesResponse>> {
    let duplicates = merger
        .find_manual_merge_candidates(DEFAULT_PROXIMITY_METERS)
        .await?;

    let ids: Vec<u64> = duplicates
        .iter()
        .flat_map(|(from, to)| [from.id, to.id])
        .collect();

    let instance_tree_ids: HashSet<u64> = trees
        .get_multiple(&ids)
        .await?
        .into_iter()
        .filter(|tree| tree.instance_id == instance.id)
        .map(|tree| tree.id)
        .collect();

    let scoped: Vec<_> = duplicates
        .into_iter()
        .filter(|(from, to)| {
            instance_tree_ids.contains(&from.id) && instance_tree_ids.contains(&to.id)
        })
        .collect();

    Ok(Json(DuplicatesResponse::new(scoped)))
}

#[post("/merge")]
pub async fn merge_duplicates_action(
    _user: RequirePermission<TreeDelete>,
    instance: CurrentInstance,
    trees: Injected<TreeService>,
    merger: Injected<TreeMergerService>,
    payload: Json<MergeDuplicatesPayload>,
) -> Result<HttpResponse> {
    let src = payload
        .src
        .parse::<u64>()
        .map_err(|_| Error::BadRequestMessage("Invalid src tree id.".to_string()))?;

    let dst = payload
        .dst
        .parse::<u64>()
        .map_err(|_| Error::BadRequestMessage("Invalid dst tree id.".to_string()))?;

    trees.get_tree_for_instance(src, instance.id).await?;
    trees.get_tree_for_instance(dst, instance.id).await?;

    merger.merge_pair(src, dst).await?;

    Ok(HttpResponse::NoContent().finish())
}
