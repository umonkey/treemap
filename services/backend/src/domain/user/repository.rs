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
    pub async fn all(&self) -> Result<Vec<User>> {
        let query = SelectQuery::new(TABLE)
            .with_order_desc("last_active_at")
            .with_order_desc("id");
        self.query_multiple(query).await
    }

    pub async fn get(&self, id: u64) -> Result<Option<User>> {
        let query = SelectQuery::new(TABLE).with_condition("id", Value::from(id as i64));
        self.query_single(query).await
    }

    pub async fn get_by_email(&self, email: &str) -> Result<Option<User>> {
        let query = SelectQuery::new(TABLE).with_condition("email", Value::from(email.to_string()));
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

    pub async fn get_tree_actors(&self, tree_id: u64) -> Result<Vec<User>> {
        let query = "SELECT DISTINCT * FROM users WHERE id IN (SELECT added_by FROM trees_files WHERE tree_id = ? AND deleted_at IS NULL UNION SELECT actor_id FROM journal_entries WHERE entity_kind = 'tree' AND entity_id = ?) ORDER BY id";
        let params = &[
            Value::from(tree_id as i64),
            Value::from(tree_id.to_string()),
        ];

        self.query_multiple_sql(query, params).await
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tree_file::TreeFile;
    use crate::services::AppState;
    use crate::services::ContextExt;

    async fn setup() -> Arc<UserRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<UserRepository>()
                .expect("Error creating user repository."),
        )
    }

    #[tokio::test]
    async fn test_get_tree_actors() {
        let repo = setup().await;
        let db = repo.db.clone();

        let user1 = User {
            id: 1,
            email: "user1@example.com".to_string(),
            name: "User 1".to_string(),
            ..Default::default()
        };
        repo.add(&user1).await.expect("Failed to add user 1");

        let user2 = User {
            id: 2,
            email: "user2@example.com".to_string(),
            name: "User 2".to_string(),
            ..Default::default()
        };
        repo.add(&user2).await.expect("Failed to add user 2");

        // Link a tree file by user 1
        let link = TreeFile {
            id: 1,
            tree_id: 100,
            file_id: 1,
            added_at: 100,
            added_by: 1,
            ..Default::default()
        };
        db.execute_sql(
            "INSERT INTO `trees_files` (`id`, `tree_id`, `file_id`, `sort_order`, `added_at`, `added_by`, `deleted_at`, `deleted_by`) VALUES (?, ?, ?, ?, ?, ?, NULL, NULL)",
            &[
                Value::from(link.id as i64),
                Value::from(link.tree_id as i64),
                Value::from(link.file_id as i64),
                Value::from(link.sort_order as i64),
                Value::from(link.added_at as i64),
                Value::from(link.added_by as i64),
            ],
        )
        .await
        .expect("Failed to add tree file link");

        // Add a journal entry by user 2
        db.execute_sql(
            "INSERT INTO `journal_entries` (`id`, `entity_kind`, `entity_id`, `action`, `occurred_at`, `actor_id`, `source`, `correlation_id`, `changes`) VALUES (?, 'tree', ?, 'updated', ?, ?, 'web', NULL, ?)",
            &[
                Value::from(1_i64),
                Value::from("100"),
                Value::from(200_i64),
                Value::from(2_i64),
                Value::from(r#"[{"field":"state","old":null,"new":"alive"}]"#),
            ],
        )
        .await
        .expect("Failed to add journal entry");

        let actors = repo
            .get_tree_actors(100)
            .await
            .expect("Failed to get actors");
        assert_eq!(actors.len(), 2);
        assert!(actors.iter().any(|u| u.id == 1));
        assert!(actors.iter().any(|u| u.id == 2));
    }
}
