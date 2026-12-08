//! Attach files to water sources.

use super::models::WaterFile;
use super::repository::WaterFileRepository;
use crate::actions::file::FileRead;
use crate::domain::file::FileRepository;
use crate::domain::water::WaterRepository;
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::{get_timestamp, get_unique_id};
use log::info;
use std::collections::HashSet;
use std::sync::Arc;

pub struct WaterFileService {
    files: Arc<FileRepository>,
    sources: Arc<WaterRepository>,
    water_files: Arc<WaterFileRepository>,
}

impl WaterFileService {
    pub async fn attach(
        &self,
        instance_id: u64,
        water_source_id: u64,
        user_id: u64,
        file_ids: Vec<u64>,
    ) -> Result<()> {
        let source = self
            .sources
            .get(water_source_id)
            .await?
            .ok_or(Error::WaterNotFound)?;

        if source.instance_id != instance_id {
            return Err(Error::WaterNotFound);
        }

        for file_id in &file_ids {
            let file = self.files.get(*file_id).await?.ok_or(Error::FileNotFound)?;

            if file.is_deleted() || file.instance_id != instance_id {
                return Err(Error::FileNotFound);
            }

            if file.created_by != user_id {
                return Err(Error::AccessDenied);
            }

            self.water_files
                .add(&WaterFile {
                    id: get_unique_id()?,
                    water_source_id,
                    file_id: *file_id,
                    added_at: get_timestamp(),
                    added_by: user_id,
                })
                .await?;
        }

        info!(
            "Attached {} file(s) to water source {water_source_id} for user {user_id}.",
            file_ids.len()
        );

        Ok(())
    }

    /// Return listable files attached to `water_source_id`.
    pub async fn list_files(
        &self,
        instance_id: u64,
        water_source_id: u64,
        base_url: &str,
    ) -> Result<Vec<FileRead>> {
        let source = self
            .sources
            .get(water_source_id)
            .await?
            .ok_or(Error::WaterNotFound)?;

        if source.instance_id != instance_id {
            return Err(Error::WaterNotFound);
        }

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
                    files.push(FileRead::from_file_details(&details, base_url));
                }
            }
        }

        Ok(files)
    }
}

impl Injectable for WaterFileService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            files: Arc::new(ctx.build::<FileRepository>()?),
            sources: Arc::new(ctx.build::<WaterRepository>()?),
            water_files: Arc::new(ctx.build::<WaterFileRepository>()?),
        })
    }
}
