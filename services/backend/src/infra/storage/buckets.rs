//! Defines wrappers for the different storage buckets.

use super::base::{CompletedPart, StorageDriver, StorageFile};
#[cfg(not(test))]
use crate::infra::secrets::require_secret;
use crate::infra::secrets::{get_secret, get_secret_or, EnvVar};
use crate::types::*;
use std::sync::Arc;

pub struct Bucket {
    driver: Arc<dyn StorageDriver>,
    bucket: String,
}

impl Bucket {
    pub fn new(driver: Arc<dyn StorageDriver>, bucket: String) -> Self {
        Self { driver, bucket }
    }

    pub fn name(&self) -> &str {
        &self.bucket
    }

    pub async fn write_file(&self, path: &str, data: &[u8], public: bool) -> Result<()> {
        self.driver
            .write_file(&self.bucket, path, data, public)
            .await
    }

    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.driver.read_file(&self.bucket, path).await
    }

    pub async fn create_upload_url(&self, path: &str) -> Result<String> {
        self.driver.create_upload_url(&self.bucket, path).await
    }

    pub async fn create_read_url(&self, path: &str) -> Result<String> {
        self.driver.create_read_url(&self.bucket, path).await
    }

    pub async fn exists(&self, path: &str) -> Result<bool> {
        self.driver.exists(&self.bucket, path).await
    }

    pub async fn start_multipart_upload(&self, path: &str) -> Result<String> {
        self.driver.start_multipart_upload(&self.bucket, path).await
    }

    pub async fn create_upload_part_url(
        &self,
        path: &str,
        upload_id: &str,
        part_number: i32,
    ) -> Result<String> {
        self.driver
            .create_upload_part_url(&self.bucket, path, upload_id, part_number)
            .await
    }

    pub async fn complete_multipart_upload(
        &self,
        path: &str,
        upload_id: &str,
        parts: Vec<CompletedPart>,
    ) -> Result<()> {
        self.driver
            .complete_multipart_upload(&self.bucket, path, upload_id, parts)
            .await
    }

    pub async fn copy_file(&self, from: &str, to: &str) -> Result<()> {
        self.driver.copy_file(&self.bucket, from, to).await
    }

    pub async fn delete_file(&self, path: &str) -> Result<()> {
        self.driver.delete_file(&self.bucket, path).await
    }

    pub async fn delete_files(&self, paths: &[String]) -> Result<()> {
        self.driver.delete_files(&self.bucket, paths).await
    }

    pub async fn list_files(&self, prefix: &str) -> Result<Vec<StorageFile>> {
        self.driver.list_files(&self.bucket, prefix).await
    }
}

pub struct FileBucket {
    storage: Bucket,
}

#[allow(dead_code)]
impl FileBucket {
    pub fn new(driver: Arc<dyn StorageDriver>, bucket: String) -> Self {
        Self {
            storage: Bucket::new(driver, bucket),
        }
    }

    pub fn name(&self) -> &str {
        self.storage.name()
    }

    pub async fn write_file(&self, id: u64, data: &[u8], public: bool) -> Result<()> {
        self.storage.write_file(&id.to_string(), data, public).await
    }

    pub async fn write_file_at(&self, path: &str, data: &[u8], public: bool) -> Result<()> {
        self.storage.write_file(path, data, public).await
    }

    pub async fn read_file(&self, id: u64) -> Result<Vec<u8>> {
        self.storage.read_file(&id.to_string()).await
    }

    pub async fn read_file_at(&self, path: &str) -> Result<Vec<u8>> {
        self.storage.read_file(path).await
    }

    pub async fn create_upload_url(&self, id: u64) -> Result<String> {
        self.storage.create_upload_url(&id.to_string()).await
    }

    pub async fn create_upload_url_at(&self, path: &str) -> Result<String> {
        self.storage.create_upload_url(path).await
    }

    pub async fn copy_file(&self, from: &str, to: &str) -> Result<()> {
        self.storage.copy_file(from, to).await
    }

    pub async fn exists(&self, key: &str) -> Result<bool> {
        self.storage.exists(key).await
    }

    pub async fn start_multipart_upload(&self, key: &str) -> Result<String> {
        self.storage.start_multipart_upload(key).await
    }

    pub async fn create_upload_part_url(
        &self,
        key: &str,
        upload_id: &str,
        part_number: i32,
    ) -> Result<String> {
        self.storage
            .create_upload_part_url(key, upload_id, part_number)
            .await
    }

    pub async fn complete_multipart_upload(
        &self,
        key: &str,
        upload_id: &str,
        parts: Vec<CompletedPart>,
    ) -> Result<()> {
        self.storage
            .complete_multipart_upload(key, upload_id, parts)
            .await
    }

    pub async fn delete_file(&self, path: &str) -> Result<()> {
        self.storage.delete_file(path).await
    }

    pub async fn delete_files(&self, paths: &[String]) -> Result<()> {
        self.storage.delete_files(paths).await
    }

    pub async fn list_files(&self, prefix: &str) -> Result<Vec<StorageFile>> {
        self.storage.list_files(prefix).await
    }
}

pub struct BackupBucket {
    storage: Bucket,
}

impl BackupBucket {
    pub fn new(driver: Arc<dyn StorageDriver>) -> Result<Self> {
        #[cfg(test)]
        let bucket = get_secret_or(EnvVar::BackupBucket, "backups");
        #[cfg(not(test))]
        let bucket = require_secret(EnvVar::BackupBucket)?;

        Ok(Self {
            storage: Bucket::new(driver, bucket),
        })
    }

    pub fn name(&self) -> &str {
        self.storage.name()
    }

    pub async fn write_file(&self, path: &str, data: &[u8], public: bool) -> Result<()> {
        self.storage.write_file(path, data, public).await
    }

    pub async fn list_files(&self, prefix: &str) -> Result<Vec<StorageFile>> {
        self.storage.list_files(prefix).await
    }

    pub async fn create_read_url(&self, path: &str) -> Result<String> {
        self.storage.create_read_url(path).await
    }
}

pub struct PanoramaSourceBucket {
    storage: Bucket,
}

#[allow(dead_code)]
impl PanoramaSourceBucket {
    pub fn new(driver: Arc<dyn StorageDriver>) -> Result<Self> {
        let bucket = get_secret_or(EnvVar::PanoramasSourcesBucket, "treemap-panoramas-source");

        Ok(Self {
            storage: Bucket::new(driver, bucket),
        })
    }

    pub fn name(&self) -> &str {
        self.storage.name()
    }

    pub async fn write_file(&self, path: &str, data: &[u8], public: bool) -> Result<()> {
        self.storage.write_file(path, data, public).await
    }

    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.storage.read_file(path).await
    }

    pub async fn create_upload_url(&self, path: &str) -> Result<String> {
        self.storage.create_upload_url(path).await
    }

    pub async fn create_read_url(&self, path: &str) -> Result<String> {
        self.storage.create_read_url(path).await
    }

    pub async fn exists(&self, key: &str) -> Result<bool> {
        self.storage.exists(key).await
    }

    pub async fn start_multipart_upload(&self, key: &str) -> Result<String> {
        self.storage.start_multipart_upload(key).await
    }

    pub async fn create_upload_part_url(
        &self,
        key: &str,
        upload_id: &str,
        part_number: i32,
    ) -> Result<String> {
        self.storage
            .create_upload_part_url(key, upload_id, part_number)
            .await
    }

    pub async fn complete_multipart_upload(
        &self,
        key: &str,
        upload_id: &str,
        parts: Vec<CompletedPart>,
    ) -> Result<()> {
        self.storage
            .complete_multipart_upload(key, upload_id, parts)
            .await
    }

    pub async fn delete_file(&self, path: &str) -> Result<()> {
        self.storage.delete_file(path).await
    }

    pub async fn delete_files(&self, paths: &[String]) -> Result<()> {
        self.storage.delete_files(paths).await
    }

    pub async fn list_files(&self, prefix: &str) -> Result<Vec<StorageFile>> {
        self.storage.list_files(prefix).await
    }
}

pub struct PanoramaBucket {
    storage: Bucket,
    base_url: Option<String>,
}

#[allow(dead_code)]
impl PanoramaBucket {
    pub fn new(driver: Arc<dyn StorageDriver>) -> Result<Self> {
        let bucket = get_secret_or(EnvVar::PanoramasBucket, "treemap-panoramas");
        let base_url = get_secret(EnvVar::PanoramasBucketUrl);

        Ok(Self {
            storage: Bucket::new(driver, bucket),
            base_url,
        })
    }

    pub fn name(&self) -> &str {
        self.storage.name()
    }

    pub async fn write_file(&self, path: &str, data: &[u8], public: bool) -> Result<()> {
        self.storage.write_file(path, data, public).await
    }

    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.storage.read_file(path).await
    }

    pub async fn create_upload_url(&self, path: &str) -> Result<String> {
        self.storage.create_upload_url(path).await
    }

    pub async fn create_read_url(&self, path: &str) -> Result<String> {
        if let Some(url) = &self.base_url {
            Ok(format!("{}{}", url, path))
        } else {
            self.storage.create_read_url(path).await
        }
    }

    pub async fn exists(&self, key: &str) -> Result<bool> {
        self.storage.exists(key).await
    }

    pub async fn start_multipart_upload(&self, key: &str) -> Result<String> {
        self.storage.start_multipart_upload(key).await
    }

    pub async fn create_upload_part_url(
        &self,
        key: &str,
        upload_id: &str,
        part_number: i32,
    ) -> Result<String> {
        self.storage
            .create_upload_part_url(key, upload_id, part_number)
            .await
    }

    pub async fn complete_multipart_upload(
        &self,
        key: &str,
        upload_id: &str,
        parts: Vec<CompletedPart>,
    ) -> Result<()> {
        self.storage
            .complete_multipart_upload(key, upload_id, parts)
            .await
    }

    pub async fn delete_file(&self, path: &str) -> Result<()> {
        self.storage.delete_file(path).await
    }

    pub async fn delete_files(&self, paths: &[String]) -> Result<()> {
        self.storage.delete_files(paths).await
    }

    pub async fn list_files(&self, prefix: &str) -> Result<Vec<StorageFile>> {
        self.storage.list_files(prefix).await
    }
}
