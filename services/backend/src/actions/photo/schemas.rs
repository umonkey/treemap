use crate::actions::file::FileRead;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct PhotoPath {
    pub entity_type: String,
    pub id: u64,
}

#[derive(Debug, Serialize)]
pub struct PhotoListResponse {
    pub files: Vec<FileRead>,
}

#[derive(Debug, Deserialize)]
pub struct AddPhotosPayload {
    pub files: Vec<String>,
}
