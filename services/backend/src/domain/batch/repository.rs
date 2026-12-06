//! Access to the `aws_batch_jobs` table.

use super::models::BatchJob;
use crate::infra::database::{Database, InsertQuery, SelectQuery, UpdateQuery, Value};
use crate::services::{Context, Injectable};
use crate::types::Result;
use std::sync::Arc;

const TABLE: &str = "aws_batch_jobs";

pub struct BatchJobRepository {
    db: Arc<Database>,
}

impl BatchJobRepository {
    /// Persist a new `BatchJob` row.
    pub async fn add(&self, job: &BatchJob) -> Result<()> {
        let query = InsertQuery::new(TABLE).with_values(job.to_attributes());

        self.db.add_record(query).await
    }

    /// Update an existing `BatchJob` row by `id`.
    pub async fn update(&self, id: u64, job: &BatchJob) -> Result<()> {
        let query = UpdateQuery::new(TABLE)
            .with_condition("id", Value::from(id))
            .with_values(job.to_attributes());

        self.db.update(query).await?;

        Ok(())
    }

    /// Fetch a `BatchJob` by its unique AWS Batch `job_arn`.
    pub async fn get_by_job_arn(&self, job_arn: &str) -> Result<Option<BatchJob>> {
        let query = SelectQuery::new(TABLE).with_condition("job_arn", Value::from(job_arn));

        match self.db.get_record(query).await? {
            Some(attrs) => Ok(Some(BatchJob::from_attributes(&attrs)?)),
            None => Ok(None),
        }
    }

    /// List all `BatchJob` rows for a given `(entity_type, entity_id)`, ordered by `created_at`.
    #[cfg(test)]
    pub async fn list_by_entity(&self, entity_type: &str, entity_id: u64) -> Result<Vec<BatchJob>> {
        let query = SelectQuery::new(TABLE)
            .with_condition("entity_type", Value::from(entity_type))
            .with_condition("entity_id", Value::from(entity_id))
            .with_order("created_at");

        let records = self.db.get_records(query).await?;

        records.iter().map(BatchJob::from_attributes).collect()
    }
}

impl Injectable for BatchJobRepository {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self { db: ctx.database() })
    }
}

#[cfg(test)]
mod tests {
    use super::super::models::BatchAttempt;
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> Arc<BatchJobRepository> {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        Arc::new(
            state
                .build::<BatchJobRepository>()
                .expect("Error creating batch job repository."),
        )
    }

    #[tokio::test]
    async fn test_batch_job_crud() {
        let repo = setup().await;

        let mut job = BatchJob {
            id: 1001,
            instance_id: 42,
            entity_type: "panorama".to_string(),
            entity_id: 777,
            job_arn: "arn:aws:batch:us-east-1:123:job/job-1".to_string(),
            status: "SUBMITTED".to_string(),
            status_reason: None,
            running_time: 0,
            cost_micro_usd: 0,
            cost_recorded: false,
            attempts_json: "[]".to_string(),
            created_at: 1_700_000_000,
            updated_at: 1_700_000_000,
        };

        repo.add(&job).await.expect("add batch job");

        let fetched = repo
            .get_by_job_arn(&job.job_arn)
            .await
            .expect("get by job arn")
            .expect("job should exist");

        assert_eq!(fetched, job);

        job.status = "SUCCEEDED".to_string();
        job.status_reason = Some("Essential container in task exited".to_string());
        job.running_time = 120;
        job.cost_micro_usd = 17_533;
        job.cost_recorded = true;
        job.updated_at = 1_700_000_120;
        job.set_attempts(&[BatchAttempt {
            container_instance_arn: Some("arn:aws:ecs:us-east-1:123:container-instance/c/1".into()),
            instance_type: Some("g4dn.xlarge".into()),
            hourly_rate_usd: Some(0.526),
            started_at: Some(1_700_000_000_000),
            stopped_at: Some(1_700_000_120_000),
            running_time: 120,
            cost_micro_usd: 17_533,
            cost_recorded: true,
        }])
        .expect("set attempts");

        repo.update(job.id, &job).await.expect("update batch job");

        let updated = repo
            .get_by_job_arn(&job.job_arn)
            .await
            .expect("get updated job")
            .expect("updated job should exist");

        assert_eq!(updated, job);

        let by_entity = repo
            .list_by_entity("panorama", 777)
            .await
            .expect("list by entity");

        assert_eq!(by_entity, vec![job]);

        let missing = repo
            .get_by_job_arn("arn:aws:batch:us-east-1:123:job/does-not-exist")
            .await
            .expect("get missing job");

        assert_eq!(missing, None);
    }
}
