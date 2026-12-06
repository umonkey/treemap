use super::models::User;
use crate::infra::database::{
    Database, IncrementQuery, InsertQuery, SelectQuery, UpdateQuery, Value,
};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, unique_ids};
use log::error;
use std::sync::Arc;

const TABLE: &str = "users";

pub struct UserRepository {
    db: Arc<Database>,
}

impl UserRepository {
    pub async fn all(&self, instance_id: u64) -> Result<Vec<User>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("instance_id", Value::from(instance_id as i64))
            .with_order_desc("last_active_at")
            .with_order_desc("id");
        self.query_multiple(query).await
    }

    pub async fn get(&self, id: u64) -> Result<Option<User>> {
        let query = SelectQuery::new(TABLE).with_condition("id", Value::from(id as i64));
        self.query_single(query).await
    }

    pub async fn get_by_email(&self, instance_id: u64, email: &str) -> Result<Option<User>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("instance_id", Value::from(instance_id as i64))
            .with_condition("email", Value::from(email.to_string()));
        self.query_single(query).await
    }

    pub async fn get_multiple(&self, ids: &[u64]) -> Result<Vec<User>> {
        let ids = unique_ids(ids);

        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
        let query = format!(
            "SELECT * FROM {} WHERE id IN ({})",
            TABLE,
            placeholders.join(", ")
        );
        let params: Vec<Value> = ids.into_iter().map(|id| Value::from(id as i64)).collect();

        self.query_multiple_sql(&query, &params).await
    }

    pub async fn add(&self, user: &User) -> Result<()> {
        let query = InsertQuery::new(TABLE).with_values(user.to_attributes());

        self.db.add_record(query).await.map_err(|e| {
            error!("Error creating a user: {e}");
            e
        })?;

        Ok(())
    }

    #[allow(unused)]
    pub async fn update(&self, user: &User) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(user.id as i64))
            .with_values(user.to_attributes());

        self.db.update(query).await.map_err(|e| {
            error!("Error updating a user: {e}");
            e
        })?;

        Ok(())
    }

    pub async fn update_name(&self, user_id: u64, name: &str) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(user_id as i64))
            .with_value("name", Value::from(name.to_string()));

        self.db.update(query).await.map_err(|e| {
            error!("Error updating a user: {e}");
            e
        })?;

        Ok(())
    }

    pub async fn update_userpic(&self, user_id: u64, value: &str) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(user_id as i64))
            .with_value("picture", Value::from(value.to_string()));

        self.db.update(query).await.map_err(|e| {
            error!("Error updating a user: {e}");
            e
        })?;

        Ok(())
    }

    pub async fn increment_tree_count(&self, user_id: u64) -> Result<()> {
        self.increment(user_id, "trees_count", 1).await
    }

    pub async fn increment_files_count(&self, user_id: u64, value: i64) -> Result<()> {
        self.increment(user_id, "files_count", value).await
    }

    pub async fn increment_comment_count(&self, user_id: u64) -> Result<()> {
        self.increment(user_id, "comments_count", 1).await
    }

    pub async fn touch_last_active(&self, user_id: u64) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(user_id as i64))
            .with_value("last_active_at", Value::from(get_timestamp() as i64));

        self.db.update(query).await.map_err(|e| {
            error!("Error updating last_active_at for user {user_id}: {e}");
            e
        })?;

        Ok(())
    }

    async fn increment(&self, user_id: u64, key: &str, value: i64) -> Result<()> {
        let query = IncrementQuery::new(TABLE)
            .with_condition("id", Value::from(user_id as i64))
            .with_key(key)
            .with_value(value);

        self.db.increment(query).await.map_err(|e| {
            error!("Error incrementing {key} for user {user_id}: {e}");
            e
        })?;

        self.touch_last_active(user_id).await?;

        Ok(())
    }

    async fn query_multiple_sql(&self, sql: &str, params: &[Value]) -> Result<Vec<User>> {
        let records = self.db.fetch_sql(sql, params).await?;

        records
            .iter()
            .map(User::from_attributes)
            .collect::<Result<Vec<User>>>()
    }

    async fn query_single(&self, query: SelectQuery) -> Result<Option<User>> {
        match self.db.get_record(query).await {
            Ok(Some(props)) => Ok(Some(User::from_attributes(&props)?)),
            Ok(None) => Ok(None),
            Err(err) => {
                error!("Error reading a user: {err}");
                Err(err)
            }
        }
    }

    async fn query_multiple(&self, query: SelectQuery) -> Result<Vec<User>> {
        let records = self.db.get_records(query).await?;

        records
            .iter()
            .map(User::from_attributes)
            .collect::<Result<Vec<User>>>()
    }
}

impl Injectable for UserRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}
