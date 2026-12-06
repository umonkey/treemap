//! Local SQLite messaging queue.
//!
//! Uses a dedicated `queue.sqlite` database under `DATA_DIR` (or an isolated
//! temporary database in tests) so queue writes do not contend with the main
//! application database.

use super::base::BaseQueueInterface;
use super::types::QueueMessage;
use crate::infra::database::{Database, Value};
use crate::infra::database::{DeleteQuery, InsertQuery, UpdateQuery};
use crate::types::Result;
use crate::utils::{get_timestamp, get_unique_id};
use async_trait::async_trait;
use log::debug;
use std::sync::Arc;

const TABLE: &str = "queue_messages";
const DELAY: u64 = 60;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS queue_messages (
    `id` INT NOT NULL,
    `added_at` INT NOT NULL,
    `available_at` INT NOT NULL,
    `payload` TEXT NOT NULL,
    `attempts` INT NOT NULL DEFAULT '0',
    PRIMARY KEY(`id`)
);
CREATE INDEX IF NOT EXISTS queue_messages_added_at ON queue_messages (added_at);
CREATE INDEX IF NOT EXISTS queue_messages_available_at ON queue_messages (available_at);
CREATE INDEX IF NOT EXISTS queue_messages_attempts ON queue_messages (attempts);
";

pub struct DatabaseQueue {
    db: Arc<Database>,
}

// The actual queue logic for the shared interface.
#[async_trait]
impl BaseQueueInterface for DatabaseQueue {
    async fn push(&self, payload: &str) -> Result<QueueMessage> {
        self.push_with_delay(payload, 0).await
    }

    async fn push_delayed(&self, payload: &str, delay_secs: u64) -> Result<QueueMessage> {
        self.push_with_delay(payload, delay_secs).await
    }

    async fn pop(&self) -> Result<Option<QueueMessage>> {
        let now = get_timestamp();

        let rows = self.db.fetch_sql(
            "SELECT * FROM queue_messages WHERE attempts < 10 AND available_at <= ? ORDER BY added_at LIMIT 1",
            &[Value::from(now)],
        ).await?;

        if let Some(row) = rows.into_iter().next() {
            return Ok(Some(QueueMessage::from_attributes(&row)?));
        }

        Ok(None)
    }

    async fn delete(&self, msg: &QueueMessage) -> Result<()> {
        let id = msg.id.parse::<i64>().unwrap_or_default();
        let query = DeleteQuery::new(TABLE).with_condition("id", Value::from(id));
        self.db.delete(query).await?;

        debug!("Message {} deleted from queue.", msg.id);

        Ok(())
    }

    async fn delay(&self, msg: &QueueMessage) -> Result<()> {
        let now = get_timestamp();
        let available_at = now + DELAY * msg.attempts + 1;
        let id = msg.id.parse::<i64>().unwrap_or_default();

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(id))
            .with_value("available_at", Value::from(available_at))
            .with_value("attempts", Value::from(msg.attempts + 1));

        self.db.update(query).await?;

        debug!("Message {} delayed for {} seconds.", msg.id, DELAY);
        Ok(())
    }
}

impl DatabaseQueue {
    pub async fn new() -> Result<Self> {
        let db = Arc::new(Database::new_queue().await?);
        db.execute_batch(SCHEMA).await?;
        Ok(Self { db })
    }

    async fn push_with_delay(&self, payload: &str, delay_secs: u64) -> Result<QueueMessage> {
        let id = get_unique_id()?;
        let now = get_timestamp();

        let msg = QueueMessage {
            id: id.to_string(),
            added_at: now,
            available_at: now + delay_secs,
            payload: payload.to_string(),
            attempts: 0,
        };

        let query = InsertQuery::new(TABLE).with_values(msg.to_attributes());
        self.db.add_record(query).await?;

        debug!("Message {id} added to queue with {delay_secs}s delay, payload: {payload}");

        Ok(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_push_and_pop() {
        let queue = DatabaseQueue::new().await.expect("queue init");

        assert!(queue.pop().await.expect("empty pop").is_none());

        let pushed = queue.push("hello").await.expect("push");
        assert_eq!(pushed.payload, "hello");
        assert_eq!(pushed.attempts, 0);

        let popped = queue
            .pop()
            .await
            .expect("pop")
            .expect("expected pushed message");

        assert_eq!(popped.id, pushed.id);
        assert_eq!(popped.payload, "hello");
        assert_eq!(popped.attempts, 0);
    }

    #[tokio::test]
    async fn test_push_delayed_not_immediately_available() {
        let queue = DatabaseQueue::new().await.expect("queue init");

        queue.push_delayed("later", 60).await.expect("push_delayed");

        assert!(queue.pop().await.expect("pop").is_none());
    }

    #[tokio::test]
    async fn test_delete_removes_message() {
        let queue = DatabaseQueue::new().await.expect("queue init");

        let msg = queue.push("to-delete").await.expect("push");
        queue.delete(&msg).await.expect("delete");

        assert!(queue.pop().await.expect("pop").is_none());
    }

    #[tokio::test]
    async fn test_delay_increments_attempts_and_defers_message() {
        let queue = DatabaseQueue::new().await.expect("queue init");

        let msg = queue.push("retry-me").await.expect("push");
        queue.delay(&msg).await.expect("delay");

        assert!(queue.pop().await.expect("pop").is_none());
    }
}
