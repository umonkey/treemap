//! Position in the application's journal feed, rendered as `occurred_at:id`.

use crate::infra::database::BotDatabase;
use anyhow::{bail, Context};
use libsql::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JournalCursor {
    pub occurred_at: u64,
    pub entry_id: u64,
}

impl JournalCursor {
    pub fn parse(value: &str) -> anyhow::Result<Self> {
        let (occurred_at, entry_id) = value
            .split_once(':')
            .with_context(|| format!("Malformed journal cursor: {value}"))?;

        let occurred_at = occurred_at
            .parse::<u64>()
            .with_context(|| format!("Malformed journal cursor: {value}"))?;
        let entry_id = entry_id
            .parse::<u64>()
            .with_context(|| format!("Malformed journal cursor: {value}"))?;

        Ok(Self {
            occurred_at,
            entry_id,
        })
    }

    pub fn render(&self) -> String {
        format!("{}:{}", self.occurred_at, self.entry_id)
    }
}

#[derive(Clone)]
pub struct CursorRepository {
    db: BotDatabase,
}

impl CursorRepository {
    pub fn new(db: &BotDatabase) -> Self {
        Self { db: db.clone() }
    }

    pub async fn get(&self) -> anyhow::Result<Option<JournalCursor>> {
        let row = self
            .db
            .fetch_one(
                "SELECT occurred_at, entry_id FROM journal_cursor WHERE id = 1",
                vec![],
            )
            .await?;

        match row {
            Some(row) => Ok(Some(JournalCursor {
                occurred_at: row.integer("occurred_at")? as u64,
                entry_id: row.integer("entry_id")? as u64,
            })),
            None => Ok(None),
        }
    }

    /// Returns the stored position, first inserting the start position when the
    /// bot has never consumed a feed page.
    pub async fn get_or_start(&self) -> anyhow::Result<JournalCursor> {
        if let Some(cursor) = self.get().await? {
            return Ok(cursor);
        }

        self.set(&JournalCursor::default()).await?;

        Ok(JournalCursor::default())
    }

    pub async fn ensure_start(&self) -> anyhow::Result<bool> {
        if self.get().await?.is_some() {
            return Ok(false);
        }

        self.set(&JournalCursor::default()).await?;

        Ok(true)
    }

    pub async fn set(&self, cursor: &JournalCursor) -> anyhow::Result<()> {
        self.db
            .execute(
                "INSERT INTO journal_cursor (id, occurred_at, entry_id) VALUES (1, ?, ?) \
                 ON CONFLICT(id) DO UPDATE SET \
                  occurred_at = excluded.occurred_at, entry_id = excluded.entry_id",
                vec![
                    Value::from(cursor.occurred_at as i64),
                    Value::from(cursor.entry_id as i64),
                ],
            )
            .await?;

        Ok(())
    }
}

/// Parses a cursor and rejects one that does not move forward.
pub fn require_forward(current: &JournalCursor, next: &JournalCursor) -> anyhow::Result<()> {
    if next.occurred_at < current.occurred_at
        || (next.occurred_at == current.occurred_at && next.entry_id <= current.entry_id)
    {
        bail!(
            "Journal cursor did not move forward: {} -> {}",
            current.render(),
            next.render()
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_parses_the_cursor() {
        let cursor = JournalCursor {
            occurred_at: 1_765_000_000,
            entry_id: 42,
        };

        assert_eq!(cursor.render(), "1765000000:42");
        assert_eq!(
            JournalCursor::parse("1765000000:42").expect("Parse failed."),
            cursor
        );
    }

    #[test]
    fn rejects_malformed_cursors() {
        assert!(JournalCursor::parse("42").is_err());
        assert!(JournalCursor::parse("a:1").is_err());
        assert!(JournalCursor::parse("1:b").is_err());
        assert!(JournalCursor::parse("").is_err());
    }

    #[test]
    fn rejects_backwards_movement() {
        let current = JournalCursor {
            occurred_at: 10,
            entry_id: 5,
        };

        assert!(require_forward(
            &current,
            &JournalCursor {
                occurred_at: 10,
                entry_id: 4
            }
        )
        .is_err());
        assert!(require_forward(&current, &current).is_err());
        assert!(require_forward(
            &current,
            &JournalCursor {
                occurred_at: 10,
                entry_id: 6
            }
        )
        .is_ok());
        assert!(require_forward(
            &current,
            &JournalCursor {
                occurred_at: 11,
                entry_id: 0
            }
        )
        .is_ok());
    }

    #[tokio::test]
    async fn stores_the_cursor_and_starts_at_zero() {
        let path =
            std::env::temp_dir().join(format!("osm-bot-cursor-{}.sqlite", std::process::id()));

        let _ = std::fs::remove_file(&path);

        let db = BotDatabase::open(path.to_str().expect("Invalid test path."))
            .await
            .expect("Cannot open the test database.");
        let cursor = CursorRepository::new(&db);

        assert!(cursor.ensure_start().await.expect("Insert failed."));
        assert!(!cursor.ensure_start().await.expect("Insert failed."));

        let start = cursor.get_or_start().await.expect("Read failed.");
        assert_eq!(start, JournalCursor::default());

        let next = JournalCursor {
            occurred_at: 7,
            entry_id: 8,
        };

        cursor.set(&next).await.expect("Write failed.");
        assert_eq!(cursor.get_or_start().await.expect("Read failed."), next);
    }
}
