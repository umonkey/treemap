use crate::domains::alert::AlertRepository;
use crate::domains::alert_photo::AlertPhotoRepository;
use crate::domains::outbox::OutboxRepository;
use crate::infra::secrets::{get_report_recipients, get_secret, require_secret, EnvVar};
use crate::services::dispatcher::AlertDispatcher;
use std::sync::Arc;

pub async fn dispatch_alerts_command() -> anyhow::Result<()> {
    let database_path = require_secret(EnvVar::ChatbotDatabase)?;
    let bot_token = require_secret(EnvVar::ChatbotToken)?;
    let files_base_url = require_secret(EnvVar::FilesBaseUrl)?;
    let website_url =
        get_secret(EnvVar::WebsiteUrl).unwrap_or_else(|| "http://localhost:5173".to_string());
    let report_recipients = get_report_recipients();

    let db = Arc::new(crate::infra::database::DatabaseClient::new(&database_path).await?);

    let alerts = Arc::new(AlertRepository::new(Arc::clone(&db)));
    let photos = Arc::new(AlertPhotoRepository::new(Arc::clone(&db)));
    let outbox = Arc::new(OutboxRepository::new(Arc::clone(&db)));

    log::info!("Starting Alert Dispatcher daemon...");

    let dispatcher = AlertDispatcher::new(
        bot_token,
        alerts,
        photos,
        outbox,
        report_recipients,
        website_url,
        files_base_url,
    );
    dispatcher.run().await;
    Ok(())
}
