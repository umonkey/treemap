use crate::actions::file::FileRead;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct MediaPath {
    pub entity_type: String,
    pub id: u64,
}

#[derive(Debug, Serialize)]
pub struct MediaListResponse {
    pub files: Vec<FileRead>,
}

#[derive(Debug, Serialize)]
pub struct PhotoFeedResponse {
    pub files: Vec<FileRead>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddMediaPayload {
    pub files: Vec<String>,
}
