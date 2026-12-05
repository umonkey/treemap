use crate::domains::outbox::OutboxRepository;
use crate::infra::secrets::{require_secret, EnvVar};
use crate::infra::telegram::TelegramClient;
use crate::services::outbox_dispatcher::OutboxDispatcher;
use std::sync::Arc;

pub async fn dispatch_outbox_command() -> anyhow::Result<()> {
    let database_path = require_secret(EnvVar::ChatbotDatabase)?;
    let bot_token = require_secret(EnvVar::ChatbotToken)?;

    let db = Arc::new(crate::infra::database::DatabaseClient::new(&database_path).await?);

    let outbox = Arc::new(OutboxRepository::new(Arc::clone(&db)));

    let telegram = Arc::new(TelegramClient::new(bot_token));

    log::info!("Starting Outbox Dispatcher daemon...");

    let dispatcher = OutboxDispatcher::new(telegram, outbox);
    dispatcher.run().await;
    Ok(())
}
