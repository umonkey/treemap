//! Create the correct file storage driver based on the config.

use super::base::StorageDriver;
use super::local_storage::LocalStorageDriver;
use super::s3_storage::S3StorageDriver;
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::types::*;
use std::sync::Arc;

pub fn create_driver() -> Result<Arc<dyn StorageDriver>> {
    #[cfg(test)]
    let default_storage = "local";
    #[cfg(not(test))]
    let default_storage = "s3";

    let file_storage = get_secret_or(EnvVar::FileStorage, default_storage);

    if file_storage == "s3" {
        return Ok(Arc::new(S3StorageDriver::new()?));
    }

    if file_storage == "local" {
        return Ok(Arc::new(LocalStorageDriver::new()));
    }

    Err(Error::Config(format!(
        "unsupported file storage type: {file_storage}"
    )))
}
