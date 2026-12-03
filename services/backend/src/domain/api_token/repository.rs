use super::ApiToken;
use crate::infra::database::{Database, InsertQuery, UpdateQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::get_timestamp;
use std::sync::Arc;

const TABLE: &str = "api_tokens";

pub struct ApiTokenRepository {
    db: Arc<Database>,
}

impl ApiTokenRepository {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub async fn find_by_hash(&self, token_hash: &str) -> Result<Option<ApiToken>> {
        let sql = "SELECT * FROM api_tokens WHERE token_hash = ?";
        let params = &[Value::from(token_hash)];

        let rows = self.db.fetch_sql(sql, params).await?;

        rows.first().map(ApiToken::from_attributes).transpose()
    }

    pub async fn add(&self, token: &ApiToken) -> Result<()> {
        let query = InsertQuery::new(TABLE).with_values(token.to_attributes());

        self.db.add_record(query).await
    }

    pub async fn revoke(&self, id: u64) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(id))
            .with_value("revoked_at", Value::from(get_timestamp()));

        self.db.update(query).await?;

        Ok(())
    }

    pub async fn touch(&self, id: u64) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(id))
            .with_value("last_used_at", Value::from(get_timestamp()));

        self.db.update(query).await?;

        Ok(())
    }
}

impl Injectable for ApiTokenRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self::new(ctx.database()))
    }
}
