use super::models::{Tree, TreeLocation, TreeState};
use super::schemas::*;
use crate::domain::comment::CommentEntity;
use crate::domain::journal::{Action, Change, EntityKind, JournalService};
use crate::domain::like::LikeEntity;
use crate::infra::database::{CountQuery, IncrementQuery, InsertQuery, SelectQuery, UpdateQuery};
use crate::infra::database::{Database, Value};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, unique_ids};
use log::debug;
use std::sync::Arc;

const TABLE: &str = "trees";
const MIN_BBOX_SPAN: f64 = 0.001;

fn pad_bbox(bbox: [f64; 4]) -> [f64; 4] {
    let [mut w, mut s, mut e, mut n] = bbox;

    if e - w < MIN_BBOX_SPAN {
        let center = (w + e) / 2.0;
        w = (center - MIN_BBOX_SPAN / 2.0).max(-180.0);
        e = (center + MIN_BBOX_SPAN / 2.0).min(180.0);
    }

    if n - s < MIN_BBOX_SPAN {
        let center = (s + n) / 2.0;
        s = (center - MIN_BBOX_SPAN / 2.0).max(-90.0);
        n = (center + MIN_BBOX_SPAN / 2.0).min(90.0);
    }

    [w, s, e, n]
}

pub struct TreeRepository {
    db: Arc<Database>,
    journal: Arc<JournalService>,
}

impl TreeRepository {
    pub async fn all(&self) -> Result<Vec<Tree>> {
        self.query_multiple(SelectQuery::new(TABLE)).await
    }

    pub async fn all_by_instance(&self, instance_id: u64) -> Result<Vec<Tree>> {
        let query =
            SelectQuery::new(TABLE).with_condition("instance_id", Value::from(instance_id as i64));
        self.query_multiple(query).await
    }

    pub async fn get_lightweight_locations(&self) -> Result<Vec<TreeLocation>> {
        self.fetch_lightweight_locations(None).await
    }

    pub async fn get_lightweight_locations_by_instance(
        &self,
        instance_id: u64,
    ) -> Result<Vec<TreeLocation>> {
        self.fetch_lightweight_locations(Some(instance_id)).await
    }

    async fn fetch_lightweight_locations(
        &self,
        instance_id: Option<u64>,
    ) -> Result<Vec<TreeLocation>> {
        let (sql, params) = match instance_id {
            Some(id) => (
                format!("SELECT id, lat, lon, state FROM `{TABLE}` WHERE instance_id = ?1"),
                vec![Value::from(id as i64)],
            ),
            None => (
                format!("SELECT id, lat, lon, state FROM `{TABLE}`"),
                Vec::new(),
            ),
        };

        let rows = self.db.fetch_sql(&sql, &params).await?;
        let mut locations = Vec::with_capacity(rows.len());

        for row in rows {
            locations.push(TreeLocation {
                id: row.require_u64("id")?,
                lat: row.require_f64("lat")?,
                lon: row.require_f64("lon")?,
                state: row.require_string("state")?.as_str().into(),
            });
        }

        Ok(locations)
    }

    pub async fn count(&self, instance_id: u64) -> Result<u64> {
        let sql = format!(
            "SELECT COUNT(1) AS count FROM `{TABLE}` WHERE instance_id = ?1 AND state <> 'gone' AND state <> 'replaced' AND state <> 'stump'"
        );
        let rows = self
            .db
            .fetch_sql(&sql, &[Value::from(instance_id as i64)])
            .await?;
        if let Some(row) = rows.first() {
            row.require_u64("count")
        } else {
            Ok(0)
        }
    }

    pub async fn get_active_bbox(&self, instance_id: u64) -> Result<Option<[f64; 4]>> {
        let count = self.count(instance_id).await?;

        if count == 0 {
            return Ok(None);
        }

        if count < 20 {
            let sql = format!(
                "SELECT MIN(lon) AS w, MIN(lat) AS s, MAX(lon) AS e, MAX(lat) AS n \
                 FROM `{TABLE}` \
                 WHERE instance_id = ?1 AND state NOT IN ('gone', 'replaced', 'stump')"
            );
            let rows = self
                .db
                .fetch_sql(&sql, &[Value::from(instance_id as i64)])
                .await?;

            if let Some(row) = rows.first() {
                return Ok(Some(pad_bbox([
                    row.require_f64("w")?,
                    row.require_f64("s")?,
                    row.require_f64("e")?,
                    row.require_f64("n")?,
                ])));
            }

            return Ok(None);
        }

        let low = count * 5 / 100;
        let high = (count * 95 / 100).min(count - 1);

        let w = self.active_quantile(instance_id, "lon", low).await?;
        let s = self.active_quantile(instance_id, "lat", low).await?;
        let e = self.active_quantile(instance_id, "lon", high).await?;
        let n = self.active_quantile(instance_id, "lat", high).await?;

        Ok(Some(pad_bbox([w, s, e, n])))
    }

    async fn active_quantile(&self, instance_id: u64, column: &str, offset: u64) -> Result<f64> {
        let sql = format!(
            "SELECT {column} AS val FROM `{TABLE}` \
             WHERE instance_id = ?1 AND state NOT IN ('gone', 'replaced', 'stump') \
             ORDER BY {column} ASC LIMIT 1 OFFSET ?2"
        );
        let rows = self
            .db
            .fetch_sql(
                &sql,
                &[Value::from(instance_id as i64), Value::from(offset as i64)],
            )
            .await?;

        let row = rows.first().ok_or_else(|| {
            Error::DatabaseQuery(format!(
                "Missing {column} quantile at offset {offset} for instance {instance_id}"
            ))
        })?;

        row.require_f64("val")
    }

    pub async fn get(&self, id: u64) -> Result<Option<Tree>> {
        let query = SelectQuery::new(TABLE).with_condition("id", Value::from(id as i64));
        self.query_single(query).await
    }

    pub async fn get_multiple(&self, ids: &[u64]) -> Result<Vec<Tree>> {
        let ids = unique_ids(ids);

        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
        let query = format!(
            "SELECT * FROM `{}` WHERE id IN ({})",
            TABLE,
            placeholders.join(", ")
        );
        let params: Vec<Value> = ids.into_iter().map(|id| Value::from(id as i64)).collect();

        self.fetch(&query, &params).await
    }

    pub async fn get_last_by_user(&self, instance_id: u64, user_id: u64) -> Result<Option<Tree>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("instance_id", Value::from(instance_id as i64))
            .with_condition("added_by", Value::from(user_id as i64))
            .with_order_desc("added_at")
            .with_limit(1);

        self.query_single(query).await
    }

    pub async fn get_by_bounds(&self, instance_id: u64, bounds: Bounds) -> Result<Vec<Tree>> {
        let query = "SELECT * FROM `trees` WHERE instance_id = ?1 AND `lat` <= ?2 AND lat >= ?3 AND lon <= ?4 AND lon >= ?5";

        let params = &[
            Value::from(instance_id as i64),
            Value::from(bounds.n),
            Value::from(bounds.s),
            Value::from(bounds.e),
            Value::from(bounds.w),
        ];

        self.fetch(query, params).await
    }

    pub async fn get_recently_created(
        &self,
        instance_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<Tree>> {
        self.get_recent_by_column(instance_id, "added_at", cursor, limit)
            .await
    }

    pub async fn get_recently_updated(
        &self,
        instance_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<Tree>> {
        self.get_recent_by_column(instance_id, "updated_at", cursor, limit)
            .await
    }

    async fn get_recent_by_column(
        &self,
        instance_id: u64,
        column: &str,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<Tree>> {
        match cursor {
            Some((timestamp, id)) => {
                let sql = format!(
                    "SELECT * FROM `{TABLE}` WHERE instance_id = ?1 AND ({column} < ?2 OR ({column} = ?2 AND id < ?3)) ORDER BY {column} DESC, id DESC LIMIT ?4"
                );
                let params = [
                    Value::from(instance_id as i64),
                    Value::from(timestamp as i64),
                    Value::from(id as i64),
                    Value::from(limit as i64),
                ];

                self.fetch(&sql, &params).await
            }
            None => {
                let sql = format!(
                    "SELECT * FROM `{TABLE}` WHERE instance_id = ?1 ORDER BY {column} DESC, id DESC LIMIT ?2"
                );
                let params = [Value::from(instance_id as i64), Value::from(limit as i64)];

                self.fetch(&sql, &params).await
            }
        }
    }

    pub async fn get_liked_by_user(
        &self,
        instance_id: u64,
        user_id: u64,
        cursor: Option<(u64, u64)>,
        limit: u64,
    ) -> Result<Vec<(Tree, u64)>> {
        let rows = match cursor {
            Some((updated_at, tree_id)) => {
                let sql = format!(
                    "SELECT t.*, l.updated_at AS like_updated_at FROM `{TABLE}` t JOIN likes l ON t.id = l.entity_id WHERE t.instance_id = ?1 AND l.entity_type = ?2 AND l.user_id = ?3 AND l.state = 1 AND (l.updated_at < ?4 OR (l.updated_at = ?4 AND l.entity_id < ?5)) ORDER BY l.updated_at DESC, l.entity_id DESC LIMIT ?6"
                );
                let params = [
                    Value::from(instance_id as i64),
                    Value::from(LikeEntity::Tree.as_str()),
                    Value::from(user_id as i64),
                    Value::from(updated_at as i64),
                    Value::from(tree_id as i64),
                    Value::from(limit as i64),
                ];

                self.db.fetch_sql(&sql, &params).await?
            }
            None => {
                let sql = format!(
                    "SELECT t.*, l.updated_at AS like_updated_at FROM `{TABLE}` t JOIN likes l ON t.id = l.entity_id WHERE t.instance_id = ?1 AND l.entity_type = ?2 AND l.user_id = ?3 AND l.state = 1 ORDER BY l.updated_at DESC, l.entity_id DESC LIMIT ?4"
                );
                let params = [
                    Value::from(instance_id as i64),
                    Value::from(LikeEntity::Tree.as_str()),
                    Value::from(user_id as i64),
                    Value::from(limit as i64),
                ];

                self.db.fetch_sql(&sql, &params).await?
            }
        };

        rows.iter()
            .map(|row| {
                let tree = Tree::from_attributes(row)?;
                let like_updated_at = row.require_u64("like_updated_at")?;
                Ok((tree, like_updated_at))
            })
            .collect()
    }

    pub async fn get_close(
        &self,
        instance_id: u64,
        lat: f64,
        lon: f64,
        distance: f64,
    ) -> Result<Vec<Tree>> {
        let delta = distance / 111_111.0; // meters per degree

        let bounds = Bounds {
            n: lat + delta,
            s: lat - delta,
            e: lon + delta,
            w: lon - delta,
        };

        self.get_by_bounds(instance_id, bounds).await
    }

    pub async fn get_with_no_address(&self) -> Result<Vec<Tree>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("address", Value::Null)
            .with_order_desc("updated_at");

        self.query_multiple(query).await
    }

    pub async fn get_top_height(&self, count: u64) -> Result<Vec<Tree>> {
        let query = SelectQuery::new(TABLE)
            .with_order_desc("height")
            .with_limit(count);

        self.query_multiple(query).await
    }

    pub async fn get_top_height_by_instance(
        &self,
        instance_id: u64,
        count: u64,
    ) -> Result<Vec<Tree>> {
        self.get_top_by_column(instance_id, "height", count).await
    }

    pub async fn get_top_circumference_by_instance(
        &self,
        instance_id: u64,
        count: u64,
    ) -> Result<Vec<Tree>> {
        self.get_top_by_column(instance_id, "circumference", count)
            .await
    }

    pub async fn get_top_diameter(&self, count: u64) -> Result<Vec<Tree>> {
        let query = SelectQuery::new(TABLE)
            .with_order_desc("diameter")
            .with_limit(count);

        self.query_multiple(query).await
    }

    pub async fn get_top_diameter_by_instance(
        &self,
        instance_id: u64,
        count: u64,
    ) -> Result<Vec<Tree>> {
        self.get_top_by_column(instance_id, "diameter", count).await
    }

    async fn get_top_by_column(
        &self,
        instance_id: u64,
        column: &str,
        count: u64,
    ) -> Result<Vec<Tree>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("instance_id", Value::from(instance_id as i64))
            .with_order_desc(column)
            .with_limit(count);

        self.query_multiple(query).await
    }

    /// Add a new tree.
    ///
    /// Makes sure that there's no existing tree with the same coordinates.
    pub async fn add(&self, tree: &Tree) -> Result<()> {
        self.add_linked(tree, None).await
    }

    /// Add a new tree, linking its `created` entry to a correlation id.
    pub async fn add_linked(&self, tree: &Tree, correlation: Option<&str>) -> Result<()> {
        let mut values = tree.to_attributes();
        let now = get_timestamp();

        if tree.height.is_some() {
            values.insert("height_updated_at", Value::from(now as i64));
        }

        if tree.diameter.is_some() {
            values.insert("diameter_updated_at", Value::from(now as i64));
        }

        if tree.circumference.is_some() {
            values.insert("circumference_updated_at", Value::from(now as i64));
        }

        let query = InsertQuery::new(TABLE).with_values(values);

        self.db.add_record(query).await?;

        self.journal
            .record(
                EntityKind::Tree,
                tree.id,
                Action::Created,
                tree.added_by,
                correlation,
                tree.creation_changes(),
            )
            .await
    }

    pub async fn update(&self, tree: &Tree, user_id: u64) -> Result<Tree> {
        self.update_recorded(tree, user_id, Action::Updated, None, Vec::new())
            .await
    }

    /// Update a tree and append its journal entry with an explicit action.
    pub async fn update_recorded(
        &self,
        tree: &Tree,
        user_id: u64,
        action: Action,
        correlation: Option<&str>,
        extra: Vec<Change>,
    ) -> Result<Tree> {
        let old = self.get(tree.id).await?.ok_or_else(|| {
            debug!("Could not update tree {} as it doesn't exist.", tree.id);
            Error::TreeNotFound
        })?;

        let mut values = tree.to_attributes();
        let now = get_timestamp();

        if tree.height != old.height && tree.height_updated_at <= old.height_updated_at {
            values.insert("height_updated_at", Value::from(now as i64));
        }

        if tree.diameter != old.diameter && tree.diameter_updated_at <= old.diameter_updated_at {
            values.insert("diameter_updated_at", Value::from(now as i64));
        }

        if tree.circumference != old.circumference
            && tree.circumference_updated_at <= old.circumference_updated_at
        {
            values.insert("circumference_updated_at", Value::from(now as i64));
        }

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree.id as i64))
            .with_values(values)
            .with_value("updated_at", Value::from(now as i64))
            .with_value("updated_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        let mut changes = tree.tracked_changes(&old);
        changes.extend(extra);

        self.journal
            .record(
                EntityKind::Tree,
                tree.id,
                action,
                user_id,
                correlation,
                changes,
            )
            .await?;

        Ok(tree.clone())
    }

    pub async fn update_images_timestamp(&self, tree_id: u64) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value("images_updated_at", Value::from(get_timestamp() as i64));

        self.db.update(query).await?;

        Ok(())
    }

    pub async fn update_observations_timestamp(&self, tree_id: u64) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value(
                "observations_updated_at",
                Value::from(get_timestamp() as i64),
            );

        self.db.update(query).await?;

        Ok(())
    }

    pub async fn replace(
        &self,
        old_id: u64,
        new_id: u64,
        user_id: u64,
        correlation: Option<&str>,
    ) -> Result<()> {
        let old = self.get(old_id).await?.ok_or(Error::TreeNotFound)?;

        let state = TreeState::Replaced.as_str();

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(old_id as i64))
            .with_value("state", Value::from(state.to_string()))
            .with_value("replaced_by", Value::from(new_id as i64))
            .with_value("updated_at", Value::from(get_timestamp() as i64))
            .with_value("updated_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        self.journal
            .record(
                EntityKind::Tree,
                old_id,
                Action::Replaced,
                user_id,
                correlation,
                vec![
                    Change::text("state", Some(old.state.as_str()), state),
                    Change::id("replaced_by", old.replaced_by, new_id),
                ],
            )
            .await
    }

    pub async fn update_measurement_timestamps(&self, tree: &Tree, old: &Tree) -> Result<()> {
        let mut query = UpdateQuery::new(TABLE).with_condition("id", Value::from(tree.id as i64));
        let mut has_updates = false;

        for (column, new_ts, old_ts) in [
            (
                "height_updated_at",
                tree.height_updated_at,
                old.height_updated_at,
            ),
            (
                "diameter_updated_at",
                tree.diameter_updated_at,
                old.diameter_updated_at,
            ),
            (
                "circumference_updated_at",
                tree.circumference_updated_at,
                old.circumference_updated_at,
            ),
        ] {
            if new_ts != old_ts {
                query = query.with_value(column, Value::from(new_ts as i64));
                has_updates = true;
            }
        }

        if has_updates {
            self.db.update(query).await?;
        }

        Ok(())
    }

    pub async fn update_address(&self, tree_id: u64, address: &str, user_id: u64) -> Result<()> {
        let old = self.get(tree_id).await?.ok_or(Error::TreeNotFound)?;

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value("address", Value::from(address.to_string()))
            .with_value("updated_at", Value::from(get_timestamp() as i64))
            .with_value("updated_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        self.journal
            .record(
                EntityKind::Tree,
                tree_id,
                Action::Updated,
                user_id,
                None,
                vec![Change::text("address", old.address.as_deref(), address)],
            )
            .await
    }

    pub async fn mark_gone(&self, tree_id: u64, user_id: u64) -> Result<()> {
        let old = self.get(tree_id).await?.ok_or(Error::TreeNotFound)?;

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value("state", Value::from("gone".to_string()))
            .with_value("updated_at", Value::from(get_timestamp() as i64))
            .with_value("updated_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        self.journal
            .record(
                EntityKind::Tree,
                tree_id,
                Action::Removed,
                user_id,
                None,
                vec![Change::text("state", Some(old.state.as_str()), "gone")],
            )
            .await
    }

    /// Set or clear the tree thumbnail and record it in the journal.
    pub async fn set_thumbnail(
        &self,
        tree_id: u64,
        file_id: Option<u64>,
        user_id: u64,
    ) -> Result<()> {
        let old = self.get(tree_id).await?.ok_or(Error::TreeNotFound)?;

        if old.thumbnail_file_id == file_id {
            return Ok(());
        }

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value("thumbnail_file_id", Value::from(file_id))
            .with_value("updated_at", Value::from(get_timestamp() as i64))
            .with_value("updated_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        self.journal
            .record(
                EntityKind::Tree,
                tree_id,
                Action::Updated,
                user_id,
                None,
                vec![Change::new(
                    "thumbnail_file_id",
                    old.thumbnail_file_id.map(serde_json::Value::from),
                    file_id.map(serde_json::Value::from),
                )],
            )
            .await
    }

    pub async fn increment_likes(&self, tree_id: u64, value: i64) -> Result<()> {
        self.increment(tree_id, "like_count", value).await
    }

    pub async fn update_comment_count(&self, tree_id: u64, count: u64) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value("comment_count", Value::from(count as i64));

        self.db.update(query).await?;

        debug!("Comment count for tree {} set to {}", tree_id, count);

        Ok(())
    }

    pub async fn mark_as_merged(
        &self,
        id: u64,
        replaced_by: u64,
        user_id: u64,
        correlation: Option<&str>,
    ) -> Result<()> {
        let old = self.get(id).await?.ok_or(Error::TreeNotFound)?;
        let now = get_timestamp();
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(id as i64))
            .with_value("state", Value::from("replaced".to_string()))
            .with_value("replaced_by", Value::from(replaced_by as i64))
            .with_value("updated_at", Value::from(now as i64))
            .with_value("updated_by", Value::from(user_id as i64));

        self.db.update(query).await?;

        self.journal
            .record(
                EntityKind::Tree,
                id,
                Action::Merged,
                user_id,
                correlation,
                vec![
                    Change::text("state", Some(old.state.as_str()), "replaced"),
                    Change::id("replaced_by", old.replaced_by, replaced_by),
                ],
            )
            .await
    }

    pub async fn recalculate_stats(&self, tree_id: u64) -> Result<()> {
        let comment_count = self
            .db
            .count(
                CountQuery::new("comments")
                    .with_condition("entity_type", Value::from(CommentEntity::Tree.as_str()))
                    .with_condition("entity_id", Value::from(tree_id as i64)),
            )
            .await?;
        let like_count = self
            .db
            .count(
                CountQuery::new("likes")
                    .with_condition("entity_type", Value::from(LikeEntity::Tree.as_str()))
                    .with_condition("entity_id", Value::from(tree_id as i64))
                    .with_condition("state", Value::from(1)),
            )
            .await?;

        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_value("comment_count", Value::from(comment_count as i64))
            .with_value("like_count", Value::from(like_count as i64));

        self.db.update(query).await?;
        Ok(())
    }

    pub async fn get_by_replaced_by(&self, id: u64) -> Result<Vec<Tree>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("replaced_by", Value::from(id as i64))
            .with_order("id");

        self.query_multiple(query).await
    }

    async fn increment(&self, tree_id: u64, key: &str, value: i64) -> Result<()> {
        let query = IncrementQuery::new(TABLE)
            .with_condition("id", Value::from(tree_id as i64))
            .with_key(key)
            .with_value(value);

        self.db.increment(query).await?;

        Ok(())
    }

    async fn query_single(&self, query: SelectQuery) -> Result<Option<Tree>> {
        match self.db.get_record(query).await {
            Ok(Some(props)) => Ok(Some(Tree::from_attributes(&props)?)),
            Ok(None) => Ok(None),
            Err(err) => Err(err),
        }
    }

    async fn query_multiple(&self, query: SelectQuery) -> Result<Vec<Tree>> {
        let records = self.db.get_records(query).await?;

        records.iter().map(Tree::from_attributes).collect()
    }

    async fn fetch(&self, sql: &str, params: &[Value]) -> Result<Vec<Tree>> {
        let rows = self.db.fetch_sql(sql, params).await?;

        rows.iter().map(Tree::from_attributes).collect()
    }
}

impl Injectable for TreeRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            db: ctx.database(),
            journal: Arc::new(ctx.build::<JournalService>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::journal::models::JournalEntry;
    use crate::domain::journal::repository::JournalRepository;
    use crate::domain::journal::{JournalChange, Source};
    use crate::domain::tree::TreeState;
    use crate::services::AppState;
    use crate::services::ContextExt;

    async fn setup() -> Arc<TreeRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<TreeRepository>()
                .expect("Error creating tree repository."),
        )
    }

    #[tokio::test]
    async fn test_get_by_bounds() {
        let repo = setup().await;

        repo.add(&Tree {
            id: 1,
            instance_id: 1,
            lat: 20.0,
            lon: 20.0,
            ..Default::default()
        })
        .await
        .expect("Error adding a tree.");

        // (1) The tree is within bounds and should be returned.
        let res = repo
            .get_by_bounds(
                1,
                Bounds {
                    n: 40.0,
                    e: 40.0,
                    s: 0.0,
                    w: 0.0,
                },
            )
            .await
            .expect("Error getting trees.");

        assert_eq!(1, res.len());

        // (2) The tree is outside bounds and the result should be empty.
        let res = repo
            .get_by_bounds(
                1,
                Bounds {
                    n: 40.0,
                    e: 40.0,
                    s: 30.0,
                    w: 30.0,
                },
            )
            .await
            .expect("Error getting trees.");

        assert_eq!(0, res.len());
    }

    #[tokio::test]
    async fn test_update_timestamp_on_same_value() {
        let repo = setup().await;

        let tree = Tree {
            id: 100,
            height: Some(10.0),
            height_updated_at: 1000,
            ..Default::default()
        };

        repo.add(&tree).await.expect("Error adding tree.");

        // Update with the same height but newer timestamp.
        let mut updated_tree = tree.clone();
        updated_tree.height_updated_at = 2000;

        let result = repo
            .update(&updated_tree, 1)
            .await
            .expect("Error updating tree.");

        assert_eq!(result.height_updated_at, 2000);

        let from_db = repo.get(100).await.expect("Error fetching").unwrap();
        assert_eq!(from_db.height_updated_at, 2000);
    }

    #[tokio::test]
    async fn test_count_filters() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        repo.add(&Tree {
            id: 1,
            instance_id: 1,
            state: TreeState::Alive,
            ..Default::default()
        })
        .await
        .unwrap();
        repo.add(&Tree {
            id: 2,
            instance_id: 1,
            state: TreeState::Alive,
            ..Default::default()
        })
        .await
        .unwrap();
        repo.add(&Tree {
            id: 3,
            instance_id: 1,
            state: TreeState::Gone,
            ..Default::default()
        })
        .await
        .unwrap();
        repo.add(&Tree {
            id: 4,
            instance_id: 1,
            state: TreeState::Replaced,
            ..Default::default()
        })
        .await
        .unwrap();
        repo.add(&Tree {
            id: 5,
            instance_id: 1,
            state: TreeState::Stump,
            ..Default::default()
        })
        .await
        .unwrap();

        let count = repo.count(1).await.unwrap();
        assert_eq!(count, 2);
    }

    async fn changes_for(repo: &TreeRepository, tree_id: u64) -> Vec<JournalChange> {
        JournalRepository::new(repo.db.clone())
            .find_changes(EntityKind::Tree, tree_id, None, None)
            .await
            .expect("Error reading journal.")
    }

    async fn entries_for(repo: &TreeRepository, tree_id: u64) -> Vec<(String, Option<String>)> {
        let rows = repo
            .db
            .fetch_sql(
                "SELECT action, correlation_id FROM journal_entries WHERE entity_kind = 'tree' AND entity_id = ? ORDER BY id",
                &[Value::from(tree_id.to_string())],
            )
            .await
            .expect("Error reading journal entries.");

        rows.iter()
            .map(|row| {
                (
                    row.require_string("action").expect("Missing action."),
                    row.get_string("correlation_id")
                        .expect("Missing correlation id."),
                )
            })
            .collect()
    }

    #[tokio::test]
    async fn test_add_records_created_entry_without_default_fields() {
        let repo = setup().await;

        repo.add(&Tree {
            id: 10,
            lat: 40.0,
            lon: 44.0,
            species: "Tilia".to_string(),
            ..Default::default()
        })
        .await
        .expect("Error adding tree.");

        let changes = changes_for(&repo, 10).await;
        let fields: Vec<&str> = changes.iter().map(|change| change.field.as_str()).collect();
        let entries = entries_for(&repo, 10).await;

        assert_eq!(changes.len(), 3);
        assert_eq!(entries, vec![("created".to_string(), None)]);
        assert_eq!(fields, vec!["species", "lat", "lon"]);
        assert!(!fields.contains(&"state"));
        assert!(!fields.contains(&"notes"));
    }

    #[tokio::test]
    async fn test_update_records_one_entry_for_multiple_fields() {
        let repo = setup().await;

        repo.add(&Tree {
            id: 11,
            lat: 40.0,
            lon: 44.0,
            ..Default::default()
        })
        .await
        .expect("Error adding tree.");

        let mut tree = repo.get(11).await.unwrap().unwrap();
        tree.height = Some(10.0);
        tree.species = "Quercus".to_string();

        repo.update(&tree, 1).await.expect("Error updating tree.");

        let changes = changes_for(&repo, 11).await;
        let newest = changes
            .iter()
            .map(|change| change.entry_id)
            .max()
            .expect("Missing journal changes.");
        let updated: Vec<&JournalChange> = changes
            .iter()
            .filter(|change| change.entry_id == newest)
            .collect();

        assert_eq!(updated.len(), 2);
        assert_eq!(updated[0].entry_id, updated[1].entry_id);

        let fields: Vec<&str> = updated.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(fields, vec!["species", "height"]);
    }

    #[tokio::test]
    async fn test_unchanged_update_records_nothing() {
        let repo = setup().await;

        repo.add(&Tree {
            id: 12,
            lat: 40.0,
            lon: 44.0,
            ..Default::default()
        })
        .await
        .expect("Error adding tree.");

        let tree = repo.get(12).await.unwrap().unwrap();
        repo.update(&tree, 1).await.expect("Error updating tree.");

        let entries = entries_for(&repo, 12).await;

        assert_eq!(entries, vec![("created".to_string(), None)]);
    }

    #[tokio::test]
    async fn test_replace_records_two_entries_with_one_correlation() {
        let repo = setup().await;

        repo.add(&Tree {
            id: 20,
            lat: 40.0,
            lon: 44.0,
            ..Default::default()
        })
        .await
        .expect("Error adding tree.");

        let correlation = "replace-correlation";
        let new = Tree {
            id: 21,
            lat: 40.0,
            lon: 44.0,
            species: "Tilia".to_string(),
            replaces: Some(20),
            ..Default::default()
        };

        repo.add_linked(&new, Some(correlation))
            .await
            .expect("Error adding replacement.");
        repo.replace(20, 21, 1, Some(correlation))
            .await
            .expect("Error replacing tree.");

        let old_entries = entries_for(&repo, 20).await;
        let new_entries = entries_for(&repo, 21).await;

        let old_replaced = old_entries
            .iter()
            .find(|(action, _)| action == "replaced")
            .expect("Missing replaced entry.");
        let new_created = new_entries
            .iter()
            .find(|(action, _)| action == "created")
            .expect("Missing created entry.");

        assert_eq!(old_replaced.1.as_deref(), Some(correlation));
        assert_eq!(new_created.1.as_deref(), Some(correlation));

        let old_tree = repo
            .get(20)
            .await
            .expect("Error fetching old tree.")
            .expect("Old tree not found.");
        assert_eq!(old_tree.state, TreeState::Replaced);
        assert_eq!(old_tree.replaced_by, Some(21));
    }

    #[tokio::test]
    async fn test_merge_records_source_and_target_with_one_correlation() {
        let repo = setup().await;

        repo.add(&Tree {
            id: 30,
            lat: 40.0,
            lon: 44.0,
            ..Default::default()
        })
        .await
        .expect("Error adding target tree.");
        repo.add(&Tree {
            id: 31,
            lat: 40.0,
            lon: 44.0,
            state: TreeState::Gone,
            ..Default::default()
        })
        .await
        .expect("Error adding source tree.");

        let correlation = "merge-correlation";
        let target = repo.get(30).await.unwrap().unwrap();

        repo.update_recorded(
            &target,
            1,
            Action::Merged,
            Some(correlation),
            vec![Change::id("merged_from", None, 31)],
        )
        .await
        .expect("Error updating target tree.");
        repo.mark_as_merged(31, 30, 1, Some(correlation))
            .await
            .expect("Error marking tree as merged.");

        let target_entries = entries_for(&repo, 30).await;
        let source_entries = entries_for(&repo, 31).await;

        let target_merged: Vec<&(String, Option<String>)> = target_entries
            .iter()
            .filter(|(action, _)| action == "merged")
            .collect();
        let source_merged = source_entries
            .iter()
            .find(|(action, _)| action == "merged")
            .expect("Missing source merge entry.");

        assert_eq!(target_merged.len(), 1);
        assert_eq!(target_merged[0].1.as_deref(), Some(correlation));
        assert_eq!(source_merged.1.as_deref(), Some(correlation));

        let target_changes = changes_for(&repo, 30).await;
        let merged_from = target_changes
            .iter()
            .find(|change| change.field == "merged_from")
            .expect("Missing merged_from change on target.");

        assert_eq!(merged_from.new_value.as_deref(), Some("31"));
    }

    #[test]
    fn test_journal_registry_rejects_unknown_field() {
        assert!(crate::domain::journal::registry::validate(EntityKind::Tree, "bogus").is_err());
        assert!(crate::domain::journal::registry::validate(EntityKind::Tree, "species").is_ok());
    }

    #[tokio::test]
    async fn test_journal_changes_round_trip_null_zero_and_empty() {
        let repo = setup().await;

        repo.journal
            .record(
                EntityKind::Tree,
                40,
                Action::Updated,
                1,
                None,
                vec![
                    Change::new("notes", None, Some(serde_json::Value::Null)),
                    Change::new("height", None, Some(serde_json::Value::from(0i64))),
                    Change::text("species", None, ""),
                ],
            )
            .await
            .expect("Error recording entry.");

        let changes = changes_for(&repo, 40).await;
        let notes = changes
            .iter()
            .find(|change| change.field == "notes")
            .expect("Missing notes change.");
        let height = changes
            .iter()
            .find(|change| change.field == "height")
            .expect("Missing height change.");
        let species = changes
            .iter()
            .find(|change| change.field == "species")
            .expect("Missing species change.");

        assert_eq!(notes.new_value, None);
        assert_eq!(height.new_value.as_deref(), Some("0"));
        assert_eq!(species.new_value.as_deref(), Some(""));
    }

    #[tokio::test]
    async fn test_journal_pages_flattened_changes() {
        let repo = setup().await;
        let journal = JournalRepository::new(repo.db.clone());

        let entries = [
            JournalEntry {
                id: 200,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Updated,
                occurred_at: 2000,
                actor_id: 1,
                source: Source::Web,
                correlation_id: None,
                changes: vec![
                    Change::text("notes", None, "first"),
                    Change::text("species", None, "second"),
                ],
            },
            JournalEntry {
                id: 100,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Updated,
                occurred_at: 1000,
                actor_id: 1,
                source: Source::Web,
                correlation_id: None,
                changes: vec![
                    Change::text("height", None, "1"),
                    Change::text("circumference", None, "2"),
                    Change::text("state", None, "3"),
                ],
            },
        ];

        for entry in &entries {
            journal.append(entry).await.expect("Error appending entry.");
        }

        let page = journal
            .find_changes(EntityKind::Tree, 42, Some(3), Some(1))
            .await
            .expect("Error reading journal.");

        let fields: Vec<&str> = page.iter().map(|change| change.field.as_str()).collect();

        assert_eq!(fields, vec!["species", "height", "circumference"]);
        assert_eq!(page[0].entry_id, 200);
        assert_eq!(page[2].entry_id, 100);
    }

    #[tokio::test]
    async fn test_journal_triggers_abort_update_and_delete() {
        let repo = setup().await;

        repo.journal
            .record(
                EntityKind::Tree,
                41,
                Action::Updated,
                1,
                None,
                vec![Change::number("height", None, 5.0)],
            )
            .await
            .expect("Error recording entry.");

        let update = repo
            .db
            .execute_sql("UPDATE journal_entries SET actor_id = 2", &[])
            .await;
        let delete = repo
            .db
            .execute_sql("DELETE FROM journal_entries", &[])
            .await;

        assert!(update.is_err());
        assert!(delete.is_err());
    }

    #[tokio::test]
    async fn test_journal_history_orders_by_recorded_time_not_id() {
        let repo = setup().await;
        let journal = JournalRepository::new(repo.db.clone());

        journal
            .append(&JournalEntry {
                id: 9000,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Imported,
                occurred_at: 2024,
                actor_id: 1,
                source: Source::Cli,
                correlation_id: None,
                changes: vec![Change::number("height", None, 5.0)],
            })
            .await
            .expect("Error appending old entry.");

        journal
            .append(&JournalEntry {
                id: 1,
                instance_id: 1,
                entity_kind: EntityKind::Tree,
                entity_id: 42,
                action: Action::Updated,
                occurred_at: 2026,
                actor_id: 1,
                source: Source::Web,
                correlation_id: None,
                changes: vec![Change::number("height", Some(5.0), 6.0)],
            })
            .await
            .expect("Error appending new entry.");

        let changes = changes_for(&repo, 42).await;

        assert_eq!(changes[0].occurred_at, 2026);
        assert_eq!(changes[1].occurred_at, 2024);
    }

    #[tokio::test]
    async fn test_recently_created_and_updated_cursor_pagination() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        for (id, added_at, updated_at) in [(1, 100, 300), (2, 100, 200), (3, 200, 200)] {
            repo.add(&Tree {
                id,
                instance_id: 1,
                added_at,
                updated_at,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");
        }

        let created_first = repo
            .get_recently_created(1, None, 2)
            .await
            .expect("Error fetching created page 1.");
        assert_eq!(
            created_first.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![3, 2]
        );

        let created_second = repo
            .get_recently_created(1, Some((100, 2)), 2)
            .await
            .expect("Error fetching created page 2.");
        assert_eq!(
            created_second.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1]
        );

        let updated_first = repo
            .get_recently_updated(1, None, 2)
            .await
            .expect("Error fetching updated page 1.");
        assert_eq!(
            updated_first.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 3]
        );

        let updated_second = repo
            .get_recently_updated(1, Some((200, 3)), 2)
            .await
            .expect("Error fetching updated page 2.");
        assert_eq!(
            updated_second.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![2]
        );
    }

    #[tokio::test]
    async fn test_get_liked_by_user_cursor_pagination_uses_like_timestamp() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM likes", &[])
            .await
            .expect("Error clearing likes.");
        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        for (id, tree_updated_at) in [(1, 900), (2, 100), (3, 500)] {
            repo.add(&Tree {
                id,
                instance_id: 1,
                updated_at: tree_updated_at,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");
        }

        for (tree_id, like_updated_at) in [(1, 10), (2, 20), (3, 20)] {
            repo.db
                .execute_sql(
                    "INSERT INTO likes (entity_type, entity_id, user_id, state, updated_at) VALUES ('tree', ?1, 7, 1, ?2)",
                    &[
                        Value::from(tree_id as i64),
                        Value::from(like_updated_at as i64),
                    ],
                )
                .await
                .expect("Error inserting like.");
        }

        // Non-tree like with the same entity_id must not be returned.
        repo.db
            .execute_sql(
                "INSERT INTO likes (entity_type, entity_id, user_id, state, updated_at) VALUES ('user', 1, 7, 1, 999)",
                &[],
            )
            .await
            .expect("Error inserting user like.");

        let first = repo
            .get_liked_by_user(1, 7, None, 2)
            .await
            .expect("Error fetching liked page 1.");
        assert_eq!(
            first
                .iter()
                .map(|(t, liked_at)| (t.id, *liked_at))
                .collect::<Vec<_>>(),
            vec![(3, 20), (2, 20)]
        );

        let second = repo
            .get_liked_by_user(1, 7, Some((20, 2)), 2)
            .await
            .expect("Error fetching liked page 2.");
        assert_eq!(
            second
                .iter()
                .map(|(t, liked_at)| (t.id, *liked_at))
                .collect::<Vec<_>>(),
            vec![(1, 10)]
        );
    }

    #[tokio::test]
    async fn test_get_active_bbox_empty() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        let bbox = repo
            .get_active_bbox(1)
            .await
            .expect("Error computing bbox.");

        assert_eq!(bbox, None);
    }

    #[tokio::test]
    async fn test_get_active_bbox_small_ignores_inactive_and_other_instances() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        let fixtures = [
            (1, 1, 40.1, 44.5, TreeState::Alive),
            (2, 1, 40.2, 44.6, TreeState::Dead),
            (3, 1, 10.0, 10.0, TreeState::Gone),
            (4, 1, 20.0, 20.0, TreeState::Replaced),
            (5, 1, 30.0, 30.0, TreeState::Stump),
            (6, 2, 50.0, 50.0, TreeState::Alive),
        ];

        for (id, instance_id, lat, lon, state) in fixtures {
            repo.add(&Tree {
                id,
                instance_id,
                lat,
                lon,
                state,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");
        }

        let bbox = repo
            .get_active_bbox(1)
            .await
            .expect("Error computing bbox.");

        assert_eq!(bbox, Some([44.5, 40.1, 44.6, 40.2]));
    }

    #[tokio::test]
    async fn test_get_active_bbox_trimmed_percentile_ignores_outlier() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        // 20 active trees: 18 clustered in [44.0..=44.17, 40.0..=40.17],
        // plus 1 low outlier at (0.0, 0.0) and 1 high outlier at (90.0, 80.0).
        // With count = 20: low = 20 * 5 / 100 = 1, high = (20 * 95 / 100).min(19) = 19.
        // Wait: index 19 is the 20th element (the high outlier) when count == 20.
        // Use 21 trees so low = 1 (skips index 0) and high = 19 (skips index 20).
        repo.add(&Tree {
            id: 1,
            instance_id: 1,
            lat: 0.0,
            lon: 0.0,
            state: TreeState::Alive,
            ..Default::default()
        })
        .await
        .expect("Error adding low outlier.");

        for i in 1..=19_u64 {
            let offset = i as f64 * 0.01;
            repo.add(&Tree {
                id: i + 1,
                instance_id: 1,
                lat: 40.0 + offset,
                lon: 44.0 + offset,
                state: TreeState::Alive,
                ..Default::default()
            })
            .await
            .expect("Error adding clustered tree.");
        }

        repo.add(&Tree {
            id: 21,
            instance_id: 1,
            lat: 80.0,
            lon: 90.0,
            state: TreeState::Alive,
            ..Default::default()
        })
        .await
        .expect("Error adding high outlier.");

        let bbox = repo
            .get_active_bbox(1)
            .await
            .expect("Error computing bbox.");

        assert_eq!(bbox, Some([44.01, 40.01, 44.19, 40.19]));
    }

    #[tokio::test]
    async fn test_get_active_bbox_pads_tight_cluster() {
        let repo = setup().await;

        repo.db
            .execute_sql("DELETE FROM trees", &[])
            .await
            .expect("Error clearing trees.");

        repo.add(&Tree {
            id: 1,
            instance_id: 1,
            lat: 40.17225,
            lon: 44.51282,
            state: TreeState::Alive,
            ..Default::default()
        })
        .await
        .expect("Error adding tree.");

        let bbox = repo
            .get_active_bbox(1)
            .await
            .expect("Error computing bbox.")
            .expect("Expected padded bbox.");

        assert!((bbox[2] - bbox[0] - MIN_BBOX_SPAN).abs() < 1e-9);
        assert!((bbox[3] - bbox[1] - MIN_BBOX_SPAN).abs() < 1e-9);
        assert!(((bbox[0] + bbox[2]) / 2.0 - 44.51282).abs() < 1e-9);
        assert!(((bbox[1] + bbox[3]) / 2.0 - 40.17225).abs() < 1e-9);
    }
}
