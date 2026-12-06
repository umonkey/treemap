use super::schemas::{StreetRead, StreetSearchResponse};
use crate::domain::street::{StreetReport, StreetService};
use crate::responders::csv::trees_to_csv;
use crate::services::app::{CurrentInstance, RequireAccess, TreeRead};
use crate::services::Injected;

use crate::types::Result;
use actix_web::web::{Json, Query};
use actix_web::{get, HttpResponse};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct SearchQuery {
    query: String,
}

#[derive(Debug, Deserialize)]
pub struct ReportQuery {
    pub address: String,
}

#[derive(Deserialize)]
pub struct CsvReportQuery {
    pub address: String,
}

#[get("/search")]
pub async fn search_streets_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    street_service: Injected<StreetService>,
    query: Query<SearchQuery>,
) -> Result<Json<StreetSearchResponse>> {
    let records = street_service.search(instance.id, &query.query).await?;
    let streets: Vec<StreetRead> = records.iter().map(|f| f.into()).collect();

    Ok(Json(StreetSearchResponse { streets }))
}

#[get("/report")]
pub async fn get_street_report_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    street_service: Injected<StreetService>,
    query: Query<ReportQuery>,
) -> Result<Json<StreetReport>> {
    let report = street_service
        .get_report(instance.id, &query.address)
        .await?;
    Ok(Json(report))
}

#[get("/report.csv")]
pub async fn get_street_csv_report_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    street_service: Injected<StreetService>,
    query: Query<CsvReportQuery>,
) -> Result<HttpResponse> {
    let trees = street_service
        .get_trees_on_street(instance.id, &query.address)
        .await?;
    let filename = format!("report-{}", query.address);
    trees_to_csv(trees, &filename)
}
