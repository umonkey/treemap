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
    let entity_type = RecordingEntity::parse(&path.entity_type).ok_or_else(|| {
        Error::BadRequestMessage(format!("Unsupported entity type: {}.", path.entity_type))
    })?;

    trees
        .get_tree_for_instance(path.entity_id, instance.id)
        .await?;

    if body.is_empty() {
        return Err(Error::BadRequestMessage(
            "The recording is empty.".to_string(),
        ));
    }

    if body.len() > MAX_AUDIO_BYTES {
        return Ok(HttpResponse::PayloadTooLarge().finish());
    }

    let content_type = req.content_type().to_string();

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
