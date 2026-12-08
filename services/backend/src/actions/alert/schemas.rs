use crate::domain::alert::Alert;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct AddAlertPayload {
    pub lat: f64,
    pub lon: f64,
    pub description: String,
    pub files: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAlertPayload {
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct AlertHistoryQuery {
    pub limit: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct AlertRead {
    pub id: String,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub created_at: u64,
    pub description: Option<String>,
    pub source: String,
    pub editable: bool,
    pub photo_count: u64,
    pub comment_count: u64,
}

impl AlertRead {
    pub fn from_domain(
        alert: &Alert,
        editable: bool,
        photo_count: u64,
        comment_count: u64,
    ) -> Self {
        Self {
            id: alert.id.to_string(),
            lat: alert.lat,
            lon: alert.lon,
            created_at: alert.created_at,
            description: alert.description.clone(),
            source: if alert.chat_id.is_none() {
                "web".to_string()
            } else {
                "telegram".to_string()
            },
            editable,
            photo_count,
            comment_count,
        }
    }
}
