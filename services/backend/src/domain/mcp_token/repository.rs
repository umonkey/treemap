use super::McpToken;
use crate::infra::database::{Database, DeleteQuery, InsertQuery, SelectQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use std::sync::Arc;

const TABLE: &str = "mcp_tokens";

pub struct McpTokenRepository {
    db: Arc<Database>,
}

impl McpTokenRepository {
    pub async fn add(&self, token: &McpToken) -> Result<()> {
        let query = InsertQuery::new(TABLE).with_values(token.to_attributes());

        self.db.add_record(query).await
    }

    pub async fn find_by_hash(&self, token_hash: &str) -> Result<Option<McpToken>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("token_hash", Value::from(token_hash.to_string()));

        match self.db.get_record(query).await? {
            Some(attributes) => Ok(Some(McpToken::from_attributes(&attributes)?)),
            None => Ok(None),
        }
    }

    pub async fn list_for_user(&self, user_id: u64) -> Result<Vec<McpToken>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("user_id", Value::from(user_id))
            .with_order_desc("created_at");

        self.db
            .get_records(query)
            .await?
            .iter()
            .map(McpToken::from_attributes)
            .collect()
    }

    pub async fn delete(&self, user_id: u64, id: u64) -> Result<()> {
        let query = DeleteQuery::new(TABLE)
            .with_condition("id", Value::from(id))
            .with_condition("user_id", Value::from(user_id));

        self.db.delete(query).await?;

        Ok(())
    }

    pub async fn record_use(&self, id: u64, now: u64) -> Result<()> {
        self.db
            .execute_sql(
                "UPDATE mcp_tokens SET last_used_at = ?, request_count = request_count + 1 WHERE id = ?",
                &[Value::from(now), Value::from(id)],
            )
            .await?;

        Ok(())
    }
}

impl Injectable for McpTokenRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}
