use crate::domains::alert::AlertRepository;
use crate::domains::outbox::OutboxRepository;
use crate::infra::secrets::{require_secret, EnvVar};
use crate::services::i18n::I18n;
use crate::services::pinger::AlertPinger;
use std::sync::Arc;

pub async fn dispatch_pings_command() -> anyhow::Result<()> {
    let database_path = require_secret(EnvVar::ChatbotDatabase)?;

    let db = Arc::new(crate::infra::database::DatabaseClient::new(&database_path).await?);

    let alerts = Arc::new(AlertRepository::new(Arc::clone(&db)));
    let outbox = Arc::new(OutboxRepository::new(Arc::clone(&db)));
    let i18n = Arc::new(I18n::new());

    log::info!("Starting Alert Pinger daemon...");

    let pinger = AlertPinger::new(alerts, outbox, i18n);
    pinger.run().await;
    Ok(())
}
