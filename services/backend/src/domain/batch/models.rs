//! AWS Batch job tracking models.

use crate::infra::database::{Attributes, Value};
use crate::types::{Error, Result};
use serde::{Deserialize, Serialize};

/// Per-attempt execution and pricing metadata persisted in `aws_batch_jobs.attempts_json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BatchAttempt {
    pub container_instance_arn: Option<String>,
    pub instance_type: Option<String>,
    pub hourly_rate_usd: Option<f64>,
    pub started_at: Option<i64>,
    pub stopped_at: Option<i64>,
    pub running_time: u64,
    pub cost_micro_usd: u64,
    pub cost_recorded: bool,
}

/// Persistent record for an AWS Batch job in `aws_batch_jobs`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BatchJob {
    pub id: u64,
    pub instance_id: u64,
    pub entity_type: String,
    pub entity_id: u64,
    pub job_arn: String,
    pub status: String,
    pub status_reason: Option<String>,
    pub running_time: u64,
    pub cost_micro_usd: u64,
    pub cost_recorded: bool,
    pub attempts_json: String,
    pub created_at: u64,
    pub updated_at: u64,
}

impl BatchJob {
    /// Construct a `BatchJob` from database attributes.
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            instance_id: attributes.require_u64("instance_id")?,
            entity_type: attributes.require_string("entity_type")?,
            entity_id: attributes.require_u64("entity_id")?,
            job_arn: attributes.require_string("job_arn")?,
            status: attributes.require_string("status")?,
            status_reason: attributes.get_string("status_reason")?,
            running_time: attributes.require_u64("running_time")?,
            cost_micro_usd: attributes.require_u64("cost_micro_usd")?,
            cost_recorded: attributes.require_u64("cost_recorded")? != 0,
            attempts_json: attributes.require_string("attempts_json")?,
            created_at: attributes.require_u64("created_at")?,
            updated_at: attributes.require_u64("updated_at")?,
        })
    }

    /// Convert this `BatchJob` into database attributes.
    pub fn to_attributes(&self) -> Attributes {
        let mut attrs = Attributes::default();

        attrs.insert("id", Value::from(self.id));
        attrs.insert("instance_id", Value::from(self.instance_id));
        attrs.insert("entity_type", Value::from(self.entity_type.clone()));
        attrs.insert("entity_id", Value::from(self.entity_id));
        attrs.insert("job_arn", Value::from(self.job_arn.clone()));
        attrs.insert("status", Value::from(self.status.clone()));
        attrs.insert("status_reason", Value::from(self.status_reason.clone()));
        attrs.insert("running_time", Value::from(self.running_time));
        attrs.insert("cost_micro_usd", Value::from(self.cost_micro_usd));
        attrs.insert(
            "cost_recorded",
            Value::from(if self.cost_recorded { 1_i64 } else { 0_i64 }),
        );
        attrs.insert("attempts_json", Value::from(self.attempts_json.clone()));
        attrs.insert("created_at", Value::from(self.created_at));
        attrs.insert("updated_at", Value::from(self.updated_at));

        attrs
    }

    /// Deserialize `attempts_json` into a list of `BatchAttempt` entries.
    pub fn attempts(&self) -> Result<Vec<BatchAttempt>> {
        if self.attempts_json.trim().is_empty() {
            return Ok(Vec::new());
        }

        serde_json::from_str(&self.attempts_json)
            .map_err(|e| Error::Config(format!("Invalid attempts_json for job {}: {e}", self.id)))
    }

    /// Serialize `attempts` into `attempts_json`.
    pub fn set_attempts(&mut self, attempts: &[BatchAttempt]) -> Result<()> {
        self.attempts_json = serde_json::to_string(attempts).map_err(|e| {
            Error::Config(format!(
                "Failed to serialize attempts_json for job {}: {e}",
                self.id
            ))
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attempts_json_roundtrip() {
        let mut job = BatchJob {
            id: 1,
            attempts_json: "[]".to_string(),
            ..Default::default()
        };

        assert_eq!(job.attempts().expect("empty attempts"), Vec::new());

        let attempts = vec![
            BatchAttempt {
                container_instance_arn: Some(
                    "arn:aws:ecs:us-east-1:123:container-instance/cluster/ci-1".to_string(),
                ),
                instance_type: Some("g4dn.xlarge".to_string()),
                hourly_rate_usd: Some(0.526),
                started_at: Some(1_700_000_000_000),
                stopped_at: Some(1_700_000_600_000),
                running_time: 600,
                cost_micro_usd: 87_667,
                cost_recorded: true,
            },
            BatchAttempt {
                container_instance_arn: None,
                instance_type: None,
                hourly_rate_usd: None,
                started_at: Some(1_700_000_700_000),
                stopped_at: None,
                running_time: 0,
                cost_micro_usd: 0,
                cost_recorded: false,
            },
        ];

        job.set_attempts(&attempts).expect("serialize attempts");

        let decoded = job.attempts().expect("deserialize attempts");
        assert_eq!(decoded, attempts);
    }

    #[test]
    fn test_attempts_json_empty_string_returns_empty_vec() {
        let job = BatchJob {
            id: 2,
            attempts_json: "  ".to_string(),
            ..Default::default()
        };

        assert_eq!(job.attempts().expect("empty string"), Vec::new());
    }
}
