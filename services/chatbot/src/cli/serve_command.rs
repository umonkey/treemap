use crate::domains::alert::AlertRepository;
use crate::domains::alert_photo::AlertPhotoRepository;
use crate::domains::tree::TreeRepository;
use crate::infra::secrets::{get_instance_id, require_secret, EnvVar};
use crate::services::i18n::I18n;
use std::sync::Arc;

pub async fn serve_command() -> anyhow::Result<()> {
    let database_path = require_secret(EnvVar::ChatbotDatabase)?;
    let bot_token = require_secret(EnvVar::ChatbotToken)?;
    let instance_id = get_instance_id();
    let db = Arc::new(crate::infra::database::DatabaseClient::new(&database_path).await?);

    let alerts = Arc::new(AlertRepository::new(Arc::clone(&db)));
    let photos = Arc::new(AlertPhotoRepository::new(Arc::clone(&db)));
    let i18n = Arc::new(I18n::new());
    let trees = Arc::new(TreeRepository::new(Arc::clone(&db)));
    let storage = Arc::new(crate::infra::s3::S3FileStorage::new()?);

    crate::services::chatbot::run(
        instance_id,
        bot_token,
        i18n,
        alerts,
        photos,
        trees,
        storage,
    )
    .await;

    Ok(())
}
