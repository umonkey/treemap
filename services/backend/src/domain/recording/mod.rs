//! Voice recording transcription, interpretation, and application.

mod models;
mod repository;
mod service;

pub use models::{Recording, RecordingEntity};
pub use repository::RecordingRepository;
pub use service::{PreparedRecording, RecordingService, TranscriptionResult};
