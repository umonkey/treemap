use crate::domain::file::{FileRepository, FileService};
use crate::infra::openrouter::OpenRouterClient;
use crate::services::{AppState, ContextExt};
use crate::types::{Error, Result};
use log::info;

pub async fn tag_images_command() -> Result<()> {
    let value = match std::env::args().nth(2) {
        Some(value) => value,

        None => {
            return Err(Error::BadRequestMessage(
                "Usage: treemap tag-images <limit>".to_string(),
            ));
        }
    };

    let limit: u64 = value
        .parse()
        .ok()
        .filter(|&limit| limit > 0)
        .ok_or_else(|| Error::BadRequestMessage("limit must be a positive integer".to_string()))?;

    let state = AppState::new().await?;
    let openrouter = state.build::<OpenRouterClient>()?;

    if !openrouter.is_configured() {
        return Err(Error::Config(
            "OPENROUTER_API_KEY is not configured".to_string(),
        ));
    }

    let files_repo = state.build::<FileRepository>()?;
    let file_service = state.build::<FileService>()?;

    let ids = files_repo.find_untagged_photos(limit).await?;
    let total = ids.len();

    info!(
        "Found {total} untagged photos (limit={limit}, model={}).",
        openrouter.model()
    );

    let mut tagged = 0usize;

    for (index, id) in ids.into_iter().enumerate() {
        info!("Tagging photo {id} ({}/{total})...", index + 1);
        file_service.tag_image(id).await?;
        tagged += 1;
    }

    info!("Finished tagging {tagged} photos.");

    Ok(())
}
