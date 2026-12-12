//! Recent photos enriched with their uploader and the entity they belong to.

use crate::actions::file::FileRead;
use crate::actions::user::UserRead;
use crate::domain::alert::Alert;
use crate::domain::file::FileDetails;
use crate::domain::media::Media;
use crate::domain::tree::Tree;
use crate::domain::user::User;
use crate::domain::water::WaterSource;
use crate::services::alert_loader::AlertRecord;
use crate::services::tree_loader::TreeRead;
use crate::services::water_loader::WaterSourceRead;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
pub struct PhotoFeedItem {
    #[serde(flatten)]
    pub file: FileRead,
    pub entity_type: Option<String>,
    pub entity_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PhotoFeedResponse {
    pub files: Vec<PhotoFeedItem>,
    pub users: Vec<UserRead>,
    pub trees: Vec<TreeRead>,
    pub alerts: Vec<AlertRecord>,
    pub water_sources: Vec<WaterSourceRead>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

pub struct PhotoFeedSources<'a> {
    pub users: &'a [User],
    pub trees: &'a [Tree],
    pub alerts: &'a [Alert],
    pub water_sources: &'a [WaterSource],
}

impl PhotoFeedResponse {
    pub fn from_details(
        details: &[FileDetails],
        links: &HashMap<u64, Media>,
        sources: PhotoFeedSources<'_>,
        base_url: &str,
    ) -> Self {
        let files = details
            .iter()
            .map(|details| {
                let link = links.get(&details.file.id);

                PhotoFeedItem {
                    file: FileRead::from_file_details(details, base_url),
                    entity_type: link.map(|link| link.entity_type.as_str().to_string()),
                    entity_id: link.map(|link| link.entity_id.to_string()),
                }
            })
            .collect();

        Self {
            files,
            users: sources.users.iter().map(UserRead::from).collect(),
            trees: sources.trees.iter().map(TreeRead::from_tree).collect(),
            alerts: sources
                .alerts
                .iter()
                .map(AlertRecord::from_domain)
                .collect(),
            water_sources: sources
                .water_sources
                .iter()
                .map(WaterSourceRead::from_source)
                .collect(),
            next_cursor: None,
        }
    }

    pub fn with_next_cursor(mut self, next_cursor: Option<String>) -> Self {
        self.next_cursor = next_cursor;
        self
    }
}
