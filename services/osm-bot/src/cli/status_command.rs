//! The `status` command used by the container healthcheck.
//!
//! Healthy means the last successful cycle is not older than
//! `max(2 * poll_interval, 600)` seconds. Secrets are never read here.

use crate::domain::now_timestamp;
use crate::infra::config::Config;
use crate::infra::database::BotDatabase;
use crate::infra::database::META_LAST_SUCCESS_AT;
use anyhow::Context;
use log::info;
use log::warn;

const MINIMUM_THRESHOLD_SECONDS: u64 = 600;

pub async fn status_command() -> anyhow::Result<bool> {
    let config = Config::load().context("Cannot load the configuration")?;
    let db = BotDatabase::open_existing(&config.database).await?;
    let threshold = config
        .poll_interval
        .saturating_mul(2)
        .max(MINIMUM_THRESHOLD_SECONDS);

    let Some(timestamp) = db.get_meta(META_LAST_SUCCESS_AT).await? else {
        warn!("No successful sync has been recorded.");

        return Ok(false);
    };

    let age = now_timestamp().saturating_sub(timestamp);

    if age <= threshold {
        info!("Healthy: the last successful sync was {age}s ago (limit {threshold}s).");

        Ok(true)
    } else {
        warn!("Unhealthy: the last successful sync was {age}s ago (limit {threshold}s).");

        Ok(false)
    }
}
