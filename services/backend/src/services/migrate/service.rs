use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::infra::storage::{LocalStorageDriver, S3StorageDriver, StorageDriver};
use crate::services::*;
use crate::types::*;
use log::{error, info, warn};
use std::sync::Arc;

pub struct MigrateService {
    local: Arc<dyn StorageDriver>,
    remote: Arc<dyn StorageDriver>,
    file_folder: String,
    files_bucket: String,
}

impl MigrateService {
    pub fn new(local: Arc<dyn StorageDriver>, remote: Arc<dyn StorageDriver>) -> Self {
        #[cfg(test)]
        let default_folder = "var/test-files";
        #[cfg(not(test))]
        let default_folder = "var/files";

        let files_bucket = get_secret_or(EnvVar::FilesBucket, "files");
        let file_folder = get_secret_or(EnvVar::FileFolder, default_folder);

        Self {
            local,
            remote,
            file_folder,
            files_bucket,
        }
    }

    pub async fn migrate_files(&self) -> Result<()> {
        let files = self.find_file_ids()?;

        let count = files.len();

        for id in files.into_iter() {
            let id_str = id.to_string();
            let data = self.local.read_file("", &id_str).await?;

            self.remote
                .write_file(&self.files_bucket, &id_str, &data, true)
                .await?;
        }

        info!("Copied {} files.", count);

        Ok(())
    }

    fn find_file_ids(&self) -> Result<Vec<u64>> {
        let mut res: Vec<u64> = Vec::new();
        let pattern = format!("{}/[0-9]*", self.file_folder);

        let paths = glob::glob(pattern.as_str())
            .map_err(|e| Error::Config(format!("Invalid file glob pattern '{pattern}': {e}")))?;

        for entry in paths {
            match entry {
                Ok(path) => {
                    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                        warn!("Skipping non-UTF-8 file name under {}.", self.file_folder);
                        continue;
                    };

                    match name.parse::<u64>() {
                        Ok(id) => res.push(id),

                        Err(e) => {
                            warn!("Error parsing file name: {e}");
                        }
                    }
                }

                Err(e) => {
                    error!("Error listing files: {e}");
                }
            }
        }

        Ok(res)
    }
}

impl Injectable for MigrateService {
    fn inject(_ctx: &dyn Context) -> Result<Self> {
        Ok(Self::new(
            Arc::new(LocalStorageDriver::new()),
            Arc::new(S3StorageDriver::new()?),
        ))
    }
}
