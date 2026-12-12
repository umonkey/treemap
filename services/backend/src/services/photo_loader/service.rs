//! Enrich recent photos with their uploader and attached entities.

use super::schemas::{PhotoFeedResponse, PhotoFeedSources};
use crate::domain::alert::AlertRepository;
use crate::domain::file::FileDetails;
use crate::domain::media::{Media, MediaEntity, MediaRepository};
use crate::domain::tree::TreeRepository;
use crate::domain::user::UserRepository;
use crate::domain::water::WaterRepository;
use crate::services::{Context, Injectable};
use crate::types::Result;
use crate::utils::unique_ids;
use std::collections::HashMap;
use std::sync::Arc;

pub struct PhotoLoader {
    alerts: Arc<AlertRepository>,
    media: Arc<MediaRepository>,
    trees: Arc<TreeRepository>,
    users: Arc<UserRepository>,
    waters: Arc<WaterRepository>,
}

impl PhotoLoader {
    pub async fn load(&self, details: &[FileDetails], base_url: &str) -> Result<PhotoFeedResponse> {
        let file_ids: Vec<u64> = details.iter().map(|details| details.file.id).collect();
        let links = self.media.find_by_files(&file_ids).await?;
        let links_by_file = first_link_per_file(links);

        let user_ids: Vec<u64> = details
            .iter()
            .map(|details| details.file.created_by)
            .collect();
        let (tree_ids, alert_ids, water_ids) = entity_ids(links_by_file.values());

        let users = self.users.get_multiple(&unique_ids(&user_ids)).await?;
        let trees = self.trees.get_multiple(&unique_ids(&tree_ids)).await?;
        let alerts = self.alerts.get_multiple(&unique_ids(&alert_ids)).await?;
        let water_sources = self.waters.get_multiple(&unique_ids(&water_ids)).await?;

        Ok(PhotoFeedResponse::from_details(
            details,
            &links_by_file,
            PhotoFeedSources {
                users: &users,
                trees: &trees,
                alerts: &alerts,
                water_sources: &water_sources,
            },
            base_url,
        ))
    }
}

fn first_link_per_file(links: Vec<Media>) -> HashMap<u64, Media> {
    let mut result = HashMap::new();

    for link in links {
        result.entry(link.file_id).or_insert(link);
    }

    result
}

fn entity_ids<'a>(links: impl Iterator<Item = &'a Media>) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let mut tree_ids = Vec::new();
    let mut alert_ids = Vec::new();
    let mut water_ids = Vec::new();

    for link in links {
        match link.entity_type {
            MediaEntity::Tree => tree_ids.push(link.entity_id),
            MediaEntity::Alert => alert_ids.push(link.entity_id),
            MediaEntity::Water => water_ids.push(link.entity_id),
        }
    }

    (tree_ids, alert_ids, water_ids)
}

impl Injectable for PhotoLoader {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            alerts: Arc::new(ctx.build::<AlertRepository>()?),
            media: Arc::new(ctx.build::<MediaRepository>()?),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            users: Arc::new(ctx.build::<UserRepository>()?),
            waters: Arc::new(ctx.build::<WaterRepository>()?),
        })
    }
}
