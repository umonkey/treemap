//! The `status` command used by the container healthcheck.
//!
//! Healthy means the last successful cycle is not older than
//! `max(2 * poll_interval, 600)` seconds. Secrets are never read here.

use crate::domain::now_timestamp;
use crate::infra::database::BotDatabase;
use crate::infra::database::META_LAST_SUCCESS_AT;
use crate::infra::secrets::get_database;
use crate::infra::secrets::get_poll_interval;
use log::info;
use log::warn;

const MINIMUM_THRESHOLD_SECONDS: u64 = 600;

pub async fn status_command() -> anyhow::Result<bool> {
    let database = get_database();
    let poll_interval = get_poll_interval()?;
    let db = BotDatabase::open_existing(&database).await?;
    let threshold = poll_interval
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
