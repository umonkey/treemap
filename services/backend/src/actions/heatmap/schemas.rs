use crate::domain::heatmap::HeatmapItem;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HeatmapList {
    pub heatmap: Vec<HeatmapItem>,
}
