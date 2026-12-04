use super::schemas::HeatmapList;
use crate::domain::heatmap::HeatmapService;
use crate::services::Injected;
use crate::types::*;
use actix_web::get;
use actix_web::web::Json;

#[get("")]
pub async fn get_heatmap_action(
    heatmap_service: Injected<HeatmapService>,
) -> Result<Json<HeatmapList>> {
    let heatmap = heatmap_service.get_total().await?;
    Ok(Json(HeatmapList { heatmap }))
}
