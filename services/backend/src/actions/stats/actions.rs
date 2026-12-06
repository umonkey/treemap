use super::schemas::{SpeciesStatsList, StateStatsList, StreetStatsList, TopUserList};
use crate::actions::pagination::{parse_u64_cursor, take_page_with_has_more, PaginationQuery};
use crate::domain::species::{DiversityReport, SpeciesService};
use crate::domain::stats::StatsService;
use crate::domain::tree::TreeService;
use crate::domain::user::UserService;
use crate::services::app::{CurrentInstance, RequireAccess, TreeRead};
use crate::services::tree_loader::{TreeList, TreeLoader};
use crate::services::Injected;
use crate::types::*;
use actix_web::{get, web::Json, web::Query};

const DEFAULT_MISMATCH_LIMIT: u64 = 100;
const MAX_MISMATCH_LIMIT: u64 = 500;

#[get("/height")]
pub async fn get_top_height_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    tree_service: Injected<TreeService>,
    tree_loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let trees = tree_service.get_top_by_height(instance.id).await?;
    let list = tree_loader.load_list(&trees).await?;
    Ok(Json(list))
}

#[get("/state")]
pub async fn get_state_stats_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    stats_service: Injected<StatsService>,
) -> Result<Json<StateStatsList>> {
    let stats = stats_service.count_trees_by_state(instance.id).await?;
    Ok(Json(StateStatsList { stats }))
}

#[get("/species")]
pub async fn get_species_stats_action(
    _access: RequireAccess<TreeRead>,
    species_service: Injected<SpeciesService>,
) -> Result<Json<SpeciesStatsList>> {
    let stats = species_service.get_stats().await?;
    Ok(Json(SpeciesStatsList { stats }))
}

#[get("/top-users")]
pub async fn get_top_users(
    _access: RequireAccess<TreeRead>,
    user_service: Injected<UserService>,
) -> Result<Json<TopUserList>> {
    let res = user_service.get_top_users().await?;
    Ok(Json(res.into()))
}

#[get("/diameter")]
pub async fn get_top_diameter_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    tree_service: Injected<TreeService>,
    tree_loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let trees = tree_service.get_top_by_diameter(instance.id).await?;
    let list = tree_loader.load_list(&trees).await?;
    Ok(Json(list))
}

#[get("/species/mismatch")]
pub async fn get_species_mismatch_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    tree_service: Injected<TreeService>,
    tree_loader: Injected<TreeLoader>,
    query: Query<PaginationQuery>,
) -> Result<Json<TreeList>> {
    let cursor = parse_u64_cursor(query.cursor.as_deref())?;
    let limit = query.clamped_limit(DEFAULT_MISMATCH_LIMIT, MAX_MISMATCH_LIMIT);

    let mut trees = tree_service
        .get_mismatching_species(instance.id, cursor, limit + 1)
        .await?;

    let next_cursor = if take_page_with_has_more(&mut trees, limit) {
        trees.last().map(|tree| tree.id.to_string())
    } else {
        None
    };

    let list = tree_loader
        .load_list(&trees)
        .await?
        .with_next_cursor(next_cursor);

    Ok(Json(list))
}

#[get("/streets")]
pub async fn get_top_streets_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    stats_service: Injected<StatsService>,
) -> Result<Json<StreetStatsList>> {
    let stats = stats_service.get_top_streets(instance.id).await?;
    Ok(Json(StreetStatsList { stats }))
}

#[get("/circumference")]
pub async fn get_top_circumference_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    tree_service: Injected<TreeService>,
    tree_loader: Injected<TreeLoader>,
) -> Result<Json<TreeList>> {
    let trees = tree_service.get_top_by_circumference(instance.id).await?;
    let list = tree_loader.load_list(&trees).await?;
    Ok(Json(list))
}

#[get("/diversity")]
pub async fn get_diversity_index_action(
    _access: RequireAccess<TreeRead>,
    species_service: Injected<SpeciesService>,
) -> Result<Json<DiversityReport>> {
    let report = species_service.get_diversity_index().await?;
    Ok(Json(report))
}
