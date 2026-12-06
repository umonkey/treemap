//! Database client factory.
//!
//! This code does not implement any database, but it creates the right
//! driver according to the configuration.

use super::attributes::Attributes;
use super::base::DatabaseInterface;
use super::queries::*;
use super::sqlite_database::SqliteDatabase;
use super::value::Value;
use crate::infra::secrets::{get_secret, get_secret_or, require_secret, EnvVar};
use crate::types::{Error, Result};
use log::{debug, error};
use std::sync::Arc;

#[derive(Clone)]
pub struct Database {
    db: Arc<dyn DatabaseInterface>,
}

impl Database {
    pub async fn transact(&self) -> Result<Self> {
        let db = self.db.transact().await?;
        Ok(Self { db: Arc::from(db) })
    }

    pub async fn transact_immediate(&self) -> Result<Self> {
        let db = self.db.transact_immediate().await?;
        Ok(Self { db: Arc::from(db) })
    }

    pub async fn commit(&self) -> Result<()> {
        self.db.commit().await
    }

    #[allow(dead_code)]
    pub async fn rollback(&self) -> Result<()> {
        self.db.rollback().await
    }

    pub async fn get_record(&self, query: SelectQuery) -> Result<Option<Attributes>> {
        self.db.get_record(query).await
    }

    pub async fn get_records(&self, query: SelectQuery) -> Result<Vec<Attributes>> {
        self.db.get_records(query).await
    }

    pub async fn add_record(&self, query: InsertQuery) -> Result<()> {
        self.db.add_record(query).await
    }

    pub async fn replace(&self, query: ReplaceQuery) -> Result<()> {
        self.db.replace(query).await
    }

    pub async fn update(&self, query: UpdateQuery) -> Result<u64> {
        self.db.update(query).await
    }

    pub async fn delete(&self, query: DeleteQuery) -> Result<u64> {
        self.db.delete(query).await
    }

    pub async fn increment(&self, query: IncrementQuery) -> Result<()> {
        self.db.increment(query).await
    }

    pub async fn count(&self, query: CountQuery) -> Result<u64> {
        self.db.count(query).await
    }

    pub async fn fetch_sql(&self, query: &str, params: &[Value]) -> Result<Vec<Attributes>> {
        self.db.fetch_sql(query, params).await
    }

    pub async fn execute_sql(&self, query: &str, params: &[Value]) -> Result<u64> {
        self.db.execute_sql(query, params).await
    }

    pub async fn execute_batch(&self, query: &str) -> Result<()> {
        self.db.execute_batch(query).await
    }
}

impl Database {
    fn configured_database_mode() -> String {
        #[cfg(test)]
        let default_db = "memory";
        #[cfg(not(test))]
        let default_db = "sqlite";

        get_secret_or(EnvVar::Database, default_db)
    }

    fn data_dir_file(filename: &str) -> String {
        let data_dir = get_secret_or(EnvVar::DataDir, "var");
        format!("{}/{}", data_dir.trim_end_matches('/'), filename)
    }

    pub async fn new() -> Result<Self> {
        let database = Self::configured_database_mode();

        if database == "turso" {
            debug!("Setting up a Turso database.");

            let url = require_secret(EnvVar::TursoUrl)?;
            let token = require_secret(EnvVar::TursoToken)?;

            let db = SqliteDatabase::from_remote(&url, &token).await?;

            Ok(Self { db: Arc::new(db) })
        } else if database == "memory" {
            let db = SqliteDatabase::from_memory().await?;

            Ok(Self { db: Arc::new(db) })
        } else if database == "sqlite" {
            let path = get_secret(EnvVar::SqlitePath)
                .unwrap_or_else(|| Self::data_dir_file("database.sqlite"));

            let db = SqliteDatabase::from_local(&path).await?;

            Ok(Self { db: Arc::new(db) })
        } else {
            error!("Unknown database type: {database}");
            Err(Error::Config("unknown database type".to_string()))
        }
    }

    pub async fn new_queue() -> Result<Self> {
        let database = Self::configured_database_mode();

        let db = if database == "memory" {
            SqliteDatabase::from_memory_unmigrated().await?
        } else {
            let path = Self::data_dir_file("queue.sqlite");
            SqliteDatabase::from_local_unmigrated(&path).await?
        };

        Ok(Self { db: Arc::new(db) })
    }
}
