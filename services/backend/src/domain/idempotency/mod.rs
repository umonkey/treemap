//! Stored responses for retried writes that carry an `Idempotency-Key`.

mod models;
mod repository;

pub use models::IdempotencyRecord;
pub use repository::IdempotencyRepository;
