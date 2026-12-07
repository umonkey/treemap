use serde::Deserialize;

/// Path parameters for the voice transcription endpoint.
#[derive(Debug, Deserialize)]
pub struct TranscribePath {
    pub entity_type: String,
    pub entity_id: u64,
}
