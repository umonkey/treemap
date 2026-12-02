use crate::domain::journal::Source;
use crate::services::queue_consumer::QueueConsumer;
use crate::services::AppState;
use crate::types::Result;

pub async fn dispatch_queue_command() -> Result<()> {
    let state = AppState::new().await?.with_source(Source::System);

    let consumer = QueueConsumer::new(state)?;

    consumer.run().await;

    Ok(())
}
