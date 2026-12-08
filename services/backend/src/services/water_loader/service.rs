use super::schemas::WaterDetailsRead;
use crate::actions::file::FileRead;
use crate::domain::comment::{CommentEntity, CommentRepository};
use crate::domain::file::FileRepository;
use crate::domain::user::UserRepository;
use crate::domain::water::WaterSource;
use crate::domain::water_file::WaterFileRepository;
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::unique_ids;
use std::collections::HashSet;
use std::sync::Arc;

pub struct WaterLoader {
    users: Arc<UserRepository>,
    files: Arc<FileRepository>,
    water_files: Arc<WaterFileRepository>,
    comments: Arc<CommentRepository>,
}

impl WaterLoader {
    pub async fn load(&self, instance_id: u64, source: &WaterSource) -> Result<WaterDetailsRead> {
        if source.instance_id != instance_id {
            return Err(Error::WaterNotFound);
        }

        let files = self.find_files(source.id).await?;
        let user_ids = collect_user_ids(source, &files);
        let users = self.users.get_multiple(&unique_ids(&user_ids)).await?;
        let comment_count = self
            .comments
            .count_by_entity(CommentEntity::Water, source.id)
            .await?;

        Ok(WaterDetailsRead::from_source(
            source,
            &files,
            &users,
            comment_count,
        ))
    }

    async fn find_files(&self, water_source_id: u64) -> Result<Vec<FileRead>> {
        let base_url = self.base_url();
        let mut files = Vec::new();
        let mut seen = HashSet::new();

        for link in self
            .water_files
            .find_by_water_source(water_source_id)
            .await?
        {
            if !seen.insert(link.file_id) {
                continue;
            }

            if let Some(details) = self.files.get_details(link.file_id).await? {
                if details.is_listable() {
                    files.push(FileRead::from_file_details(&details, &base_url));
                }
            }
        }

        Ok(files)
    }

    fn base_url(&self) -> String {
        get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/")
    }
}

fn collect_user_ids(source: &WaterSource, files: &[FileRead]) -> Vec<u64> {
    let mut user_ids = vec![source.created_by];

    for file in files {
        if let Ok(user_id) = file.added_by.parse::<u64>() {
            user_ids.push(user_id);
        }
    }

    user_ids
}

impl Injectable for WaterLoader {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            users: Arc::new(ctx.build::<UserRepository>()?),
            files: Arc::new(ctx.build::<FileRepository>()?),
            water_files: Arc::new(ctx.build::<WaterFileRepository>()?),
            comments: Arc::new(ctx.build::<CommentRepository>()?),
        })
    }
}
