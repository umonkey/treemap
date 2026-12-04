//! Local SQLite state for the bot.
//!
//! The database is owned by this service alone and is rebuildable, so there is
//! no migration chain: the schema is created with `CREATE TABLE IF NOT EXISTS`
//! on every start.

use anyhow::{bail, Context};
use libsql::{params_from_iter, Builder, Connection, Value};
use log::info;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const SCHEMA: &str = include_str!("../../dev/schema.sql");

const WAL_ATTEMPTS: u32 = 3;
const WAL_INITIAL_RETRY_DELAY: Duration = Duration::from_millis(200);

pub const META_LAST_SUCCESS_AT: &str = "last_success_at";

#[derive(Clone)]
pub struct BotDatabase {
    db: Arc<libsql::Database>,
}

impl BotDatabase {
    /// Opens (and creates when missing) the database and applies the schema.
    pub async fn open(path: &str) -> anyhow::Result<Self> {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("Cannot create the database directory: {parent:?}"))?;
            }
        }

        info!("Using bot database: {path}");

        Self::open_at(path, true).await
    }

    /// Opens an existing database without creating one and without touching the
    /// schema. Used by `status` so a healthcheck is read-only and never brings a
    /// fresh, schema-less file into existence.
    pub async fn open_existing(path: &str) -> anyhow::Result<Self> {
        if !Path::new(path).exists() {
            bail!("The bot database does not exist: {path}");
        }

        Self::open_at(path, false).await
    }

    async fn open_at(path: &str, apply_schema: bool) -> anyhow::Result<Self> {
        let db = Builder::new_local(path)
            .build()
            .await
            .with_context(|| format!("Cannot open the bot database: {path}"))?;

        let database = Self { db: Arc::new(db) };
        let connection = database.connect().await?;

        database.enable_wal(&connection).await?;

        if apply_schema {
            connection
                .execute_batch(SCHEMA)
                .await
                .context("Cannot apply the bot database schema")?;
        }

        Ok(database)
    }

    async fn enable_wal(&self, connection: &Connection) -> anyhow::Result<()> {
        let mut attempt = 1;
        let mut delay = WAL_INITIAL_RETRY_DELAY;

        loop {
            match connection.execute_batch("PRAGMA journal_mode = WAL;").await {
                Ok(_) => return Ok(()),
                Err(error) if attempt < WAL_ATTEMPTS => {
                    log::warn!(
                        "Cannot enable WAL (attempt {attempt}/{WAL_ATTEMPTS}): {error}. Retrying."
                    );

                    tokio::time::sleep(delay).await;

                    delay *= 2;
                    attempt += 1;
                }
                Err(error) => {
                    return Err(error).context("Cannot enable WAL on the bot database");
                }
            }
        }
    }

    pub async fn connect(&self) -> anyhow::Result<Connection> {
        let connection = self
            .db
            .connect()
            .context("Cannot open a bot database connection")?;

        connection
            .execute_batch(
                "PRAGMA busy_timeout = 5000;
                 PRAGMA synchronous = NORMAL;",
            )
            .await
            .context("Cannot set the bot database pragmas")?;

        Ok(connection)
    }

    pub async fn execute(&self, sql: &str, params: Vec<Value>) -> anyhow::Result<u64> {
        let connection = self.connect().await?;

        connection
            .execute(sql, params_from_iter(params))
            .await
            .with_context(|| format!("Cannot execute: {sql}"))
    }

    /// Executes an insert and returns the rowid it produced.
    pub async fn insert(&self, sql: &str, params: Vec<Value>) -> anyhow::Result<i64> {
        let connection = self.connect().await?;

        connection
            .execute(sql, params_from_iter(params))
            .await
            .with_context(|| format!("Cannot execute: {sql}"))?;

        Ok(connection.last_insert_rowid())
    }

    pub async fn fetch(&self, sql: &str, params: Vec<Value>) -> anyhow::Result<Vec<DbRow>> {
        let connection = self.connect().await?;
        let mut statement = connection
            .prepare(sql)
            .await
            .with_context(|| format!("Cannot prepare: {sql}"))?;
        let mut rows = statement
            .query(params_from_iter(params))
            .await
            .with_context(|| format!("Cannot execute: {sql}"))?;

        let column_count = rows.column_count();
        let mut columns = Vec::with_capacity(column_count as usize);

        for index in 0..column_count {
            let name = rows.column_name(index).unwrap_or_default().to_string();
            columns.push(name);
        }

        let mut result = Vec::new();

        while let Some(row) = rows.next().await? {
            let mut values = Vec::with_capacity(columns.len());

            for index in 0..columns.len() {
                values.push(row.get_value(index as i32)?);
            }

            result.push(DbRow {
                columns: columns.clone(),
                values,
            });
        }

        Ok(result)
    }

    pub async fn fetch_one(&self, sql: &str, params: Vec<Value>) -> anyhow::Result<Option<DbRow>> {
        Ok(self.fetch(sql, params).await?.into_iter().next())
    }

    pub async fn set_meta(&self, key: &str, value: u64) -> anyhow::Result<()> {
        self.execute(
            "INSERT INTO meta (key, value) VALUES (?, ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            vec![Value::from(key), Value::from(value as i64)],
        )
        .await?;

        Ok(())
    }

    pub async fn get_meta(&self, key: &str) -> anyhow::Result<Option<u64>> {
        let row = self
            .fetch_one(
                "SELECT value FROM meta WHERE key = ?",
                vec![Value::from(key)],
            )
            .await?;

        match row {
            Some(row) => Ok(Some(row.integer("value")? as u64)),
            None => Ok(None),
        }
    }
}

/// A query result row addressed by column name.
pub struct DbRow {
    columns: Vec<String>,
    values: Vec<Value>,
}

impl DbRow {
    fn value(&self, name: &str) -> anyhow::Result<&Value> {
        let index = self
            .columns
            .iter()
            .position(|column| column == name)
            .with_context(|| format!("Column {name} is missing from the query result"))?;

        Ok(&self.values[index])
    }

    pub fn integer(&self, name: &str) -> anyhow::Result<i64> {
        match self.value(name)? {
            Value::Integer(value) => Ok(*value),
            other => bail!("Column {name} is not an integer: {other:?}"),
        }
    }

    pub fn optional_integer(&self, name: &str) -> anyhow::Result<Option<i64>> {
        match self.value(name)? {
            Value::Integer(value) => Ok(Some(*value)),
            Value::Null => Ok(None),
            other => bail!("Column {name} is not an integer: {other:?}"),
        }
    }

    pub fn real(&self, name: &str) -> anyhow::Result<f64> {
        match self.value(name)? {
            Value::Real(value) => Ok(*value),
            Value::Integer(value) => Ok(*value as f64),
            other => bail!("Column {name} is not a real: {other:?}"),
        }
    }

    pub fn optional_real(&self, name: &str) -> anyhow::Result<Option<f64>> {
        match self.value(name)? {
            Value::Real(value) => Ok(Some(*value)),
            Value::Integer(value) => Ok(Some(*value as f64)),
            Value::Null => Ok(None),
            other => bail!("Column {name} is not a real: {other:?}"),
        }
    }

    pub fn text(&self, name: &str) -> anyhow::Result<String> {
        match self.value(name)? {
            Value::Text(value) => Ok(value.clone()),
            other => bail!("Column {name} is not text: {other:?}"),
        }
    }

    pub fn optional_text(&self, name: &str) -> anyhow::Result<Option<String>> {
        match self.value(name)? {
            Value::Text(value) => Ok(Some(value.clone())),
            Value::Null => Ok(None),
            other => bail!("Column {name} is not text: {other:?}"),
        }
    }

    pub fn boolean(&self, name: &str) -> anyhow::Result<bool> {
        Ok(self.integer(name)? != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn open_test_database(name: &str) -> BotDatabase {
        let path =
            std::env::temp_dir().join(format!("osm-bot-{name}-{}.sqlite", std::process::id()));
        let path_text = path.to_str().expect("Invalid test path.").to_string();

        let _ = std::fs::remove_file(&path);

        let database = BotDatabase::open(&path_text)
            .await
            .expect("Cannot open the test database.");

        database
    }

    #[tokio::test]
    async fn schema_is_idempotent_and_wal_is_enabled() {
        let path =
            std::env::temp_dir().join(format!("osm-bot-schema-{}.sqlite", std::process::id()));
        let path_text = path.to_str().expect("Invalid test path.").to_string();

        let _ = std::fs::remove_file(&path);

        let database = BotDatabase::open(&path_text).await.expect("Open failed.");
        drop(database);

        let database = BotDatabase::open(&path_text).await.expect("Reopen failed.");
        let connection = database.connect().await.expect("Connect failed.");
        let mut rows = connection
            .query(
                "PRAGMA journal_mode;",
                params_from_iter(std::iter::empty::<Value>()),
            )
            .await
            .expect("Cannot read journal_mode.");
        let row = rows
            .next()
            .await
            .expect("Cannot read a row.")
            .expect("Missing journal_mode row.");
        let mode: String = row.get(0).expect("Cannot read journal_mode.");

        assert_eq!(mode.to_lowercase(), "wal");

        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn meta_round_trips() {
        let database = open_test_database("meta").await;

        assert_eq!(
            database
                .get_meta(META_LAST_SUCCESS_AT)
                .await
                .expect("Read failed."),
            None
        );

        database
            .set_meta(META_LAST_SUCCESS_AT, 42)
            .await
            .expect("Write failed.");

        assert_eq!(
            database
                .get_meta(META_LAST_SUCCESS_AT)
                .await
                .expect("Read failed."),
            Some(42)
        );
    }
}
