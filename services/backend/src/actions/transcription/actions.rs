//! Handle synchronous voice transcription and interpretation.

use super::schemas::TranscribePath;
use crate::domain::recording::{
    PreparedRecording, RecordingEntity, RecordingService, TranscriptionResult,
};
use crate::domain::tree::TreeService;
use crate::services::app::{CurrentInstance, RequirePermission, TreeCreate};
use crate::services::{AppState, ContextExt, Injected};
use crate::types::{Error, Result};
use actix_web::web::{Bytes, Data, Path};
use actix_web::{post, HttpMessage, HttpRequest, HttpResponse};
use log::debug;

/// The maximum accepted audio body size (10 MB).
const MAX_AUDIO_BYTES: usize = 10 * 1024 * 1024;

#[post("/{entity_type}/{entity_id}")]
pub async fn transcribe_action(
    user_id: RequirePermission<TreeCreate>,
    instance: CurrentInstance,
    path: Path<TranscribePath>,
    req: HttpRequest,
    body: Bytes,
    state: Data<AppState>,
    trees: Injected<TreeService>,
) -> Result<HttpResponse> {
    let Some(entity_type) = RecordingEntity::parse(&path.entity_type) else {
        debug!(
            "Voice recording rejected: unsupported entity type {:?} from user {} (instance {})",
            path.entity_type, *user_id, instance.id
        );

        return Err(Error::BadRequestMessage(format!(
            "Unsupported entity type: {}.",
            path.entity_type
        )));
    };

    if let Err(error) = trees
        .get_tree_for_instance(path.entity_id, instance.id)
        .await
    {
        debug!(
            "Voice recording rejected: {} {} is not accessible for user {} (instance {}): {error}",
            entity_type.as_str(),
            path.entity_id,
            *user_id,
            instance.id
        );

        return Err(error);
    }

    if body.is_empty() {
        debug!(
            "Voice recording rejected: empty body from user {} for {} {} (instance {})",
            *user_id,
            entity_type.as_str(),
            path.entity_id,
            instance.id
        );

        return Err(Error::BadRequestMessage(
            "The recording is empty.".to_string(),
        ));
    }

    if body.len() > MAX_AUDIO_BYTES {
        debug!(
            "Voice recording rejected: {} bytes exceeds the {} byte limit from user {} for {} {} (instance {})",
            body.len(),
            MAX_AUDIO_BYTES,
            *user_id,
            entity_type.as_str(),
            path.entity_id,
            instance.id
        );

        return Ok(HttpResponse::PayloadTooLarge().finish());
    }

    let content_type = req.content_type().to_string();

    debug!(
        "Voice recording received: {} {}, {} bytes, {} from user {} (instance {})",
        entity_type.as_str(),
        path.entity_id,
        body.len(),
        content_type,
        *user_id,
        instance.id
    );

    let service = state.build::<RecordingService>()?;
    let prepared: PreparedRecording = service
        .prepare(
            instance.id,
            *user_id,
            entity_type,
            path.entity_id,
            &content_type,
            &body,
        )
        .await?;

    // The transcribe scope intentionally has no `Transaction` middleware, so
    // the write lock is held only for the apply and committed explicitly.
    let session = state.session_immediate().await?;
    let recording_service = session.build::<RecordingService>()?;
    let result: TranscriptionResult = recording_service.apply(prepared).await?;
    session.database.commit().await?;

    Ok(HttpResponse::Ok().json(result))
}
