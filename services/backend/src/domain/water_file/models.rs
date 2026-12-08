//! Link rows between water sources and files.

use crate::infra::database::Attributes;
use crate::types::Result;
use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize)]
pub struct WaterFile {
    pub id: u64,
    pub water_source_id: u64,
    pub file_id: u64,
    pub added_at: u64,
    pub added_by: u64,
}

impl WaterFile {
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            water_source_id: attributes.require_u64("water_source_id")?,
            file_id: attributes.require_u64("file_id")?,
            added_at: attributes.require_u64("added_at")?,
            added_by: attributes.require_u64("added_by")?,
        })
    }
}
