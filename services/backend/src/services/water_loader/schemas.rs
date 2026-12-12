use serde::Serialize;

use crate::actions::file::FileRead;
use crate::actions::user::UserRead;
use crate::domain::user::User;
use crate::domain::water::WaterSource;

#[derive(Clone, Debug, Serialize)]
pub struct WaterSourceRead {
    pub id: String,
    pub created_at: u64,
    pub created_by: String,
    pub updated_at: u64,
    pub lat: f64,
    pub lon: f64,
    pub status: String,
}

impl WaterSourceRead {
    pub fn from_source(source: &WaterSource) -> Self {
        Self {
            id: source.id.to_string(),
            created_at: source.created_at,
            created_by: source.created_by.to_string(),
            updated_at: source.updated_at,
            lat: source.lat,
            lon: source.lon,
            status: source.status.as_str().to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct WaterDetailsRead {
    pub id: String,
    pub created_at: u64,
    pub created_by: String,
    pub updated_at: u64,
    pub lat: f64,
    pub lon: f64,
    pub status: String,
    pub files: Vec<FileRead>,
    pub users: Vec<UserRead>,
    pub comment_count: u64,
}

impl WaterDetailsRead {
    pub fn from_source(
        source: &WaterSource,
        files: &[FileRead],
        users: &[User],
        comment_count: u64,
    ) -> Self {
        Self {
            id: source.id.to_string(),
            created_at: source.created_at,
            created_by: source.created_by.to_string(),
            updated_at: source.updated_at,
            lat: source.lat,
            lon: source.lon,
            status: source.status.as_str().to_string(),
            files: files.to_vec(),
            users: users.iter().map(UserRead::from).collect(),
            comment_count,
        }
    }
}
