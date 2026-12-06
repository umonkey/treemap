use crate::domain::batch::BatchAttempt;
use crate::infra::secrets::{get_secret, get_secret_or, require_secret, EnvVar};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use aws_config::{BehaviorVersion, Region, SdkConfig};
use aws_credential_types::Credentials;
use aws_sdk_batch::config::SharedCredentialsProvider;
use aws_sdk_batch::types::{ContainerOverrides, KeyValuePair};
use aws_sdk_pricing::types::{Filter, FilterType};
use log::{error, warn};
use std::collections::HashMap;
use tokio::sync::RwLock;

const PRICING_API_REGION: &str = "us-east-1";

pub struct BatchClient {
    client: aws_sdk_batch::Client,
    ecs_client: aws_sdk_ecs::Client,
    pricing_client: aws_sdk_pricing::Client,
    aws_region: String,
    job_queue: String,
    files_key: String,
    files_secret: String,
    files_region: String,
    files_endpoint: String,
    container_instance_types: RwLock<HashMap<String, String>>,
    instance_hourly_rates: RwLock<HashMap<String, f64>>,
}

/// Snapshot of a processing job's state.
pub struct JobStatus {
    pub status: String,
    pub status_reason: Option<String>,
    pub running_time: u64,
    pub log_stream: Option<String>,
    pub attempts: Vec<BatchAttempt>,
}

impl BatchClient {
    pub fn new() -> Result<Self> {
        let job_queue = get_secret_or(EnvVar::BatchJobQueue, "treemap-transcode");
        let aws_key = require_secret(EnvVar::AwsKey)?;
        let aws_secret = require_secret(EnvVar::AwsSecret)?;
        let aws_region = require_secret(EnvVar::AwsRegion)?;

        let files_key = get_secret(EnvVar::FilesKey).unwrap_or_default();
        let files_secret = get_secret(EnvVar::FilesSecret).unwrap_or_default();
        let files_region = get_secret_or(EnvVar::FilesRegion, "us-east-1");
        let files_endpoint = get_secret(EnvVar::FilesEndpoint).unwrap_or_default();

        let credentials =
            Credentials::new(&aws_key, &aws_secret, None, None, env!("CARGO_PKG_NAME"));
        let credentials = SharedCredentialsProvider::new(credentials);

        let timeout = aws_config::timeout::TimeoutConfig::builder()
            .connect_timeout(std::time::Duration::from_secs(30))
            .build();

        let sdk_config = SdkConfig::builder()
            .region(Region::new(aws_region.clone()))
            .credentials_provider(credentials.clone())
            .timeout_config(timeout.clone())
            .behavior_version(BehaviorVersion::latest())
            .build();

        let pricing_config = SdkConfig::builder()
            .region(Region::new(PRICING_API_REGION))
            .credentials_provider(credentials)
            .timeout_config(timeout)
            .behavior_version(BehaviorVersion::latest())
            .build();

        let client = aws_sdk_batch::Client::new(&sdk_config);
        let ecs_client = aws_sdk_ecs::Client::new(&sdk_config);
        let pricing_client = aws_sdk_pricing::Client::new(&pricing_config);

        Ok(Self {
            client,
            ecs_client,
            pricing_client,
            aws_region,
            job_queue,
            files_key,
            files_secret,
            files_region,
            files_endpoint,
            container_instance_types: RwLock::new(HashMap::new()),
            instance_hourly_rates: RwLock::new(HashMap::new()),
        })
    }

    #[allow(dead_code)]
    pub async fn extract(
        &self,
        job_name: &str,
        mask_size: f64,
        dataset_url: &str,
        result_url: &str,
    ) -> Result<String> {
        let envs = vec![
            KeyValuePair::builder()
                .name("AWS_ACCESS_KEY_ID")
                .value(&self.files_key)
                .build(),
            KeyValuePair::builder()
                .name("AWS_SECRET_ACCESS_KEY")
                .value(&self.files_secret)
                .build(),
            KeyValuePair::builder()
                .name("AWS_REGION")
                .value(&self.files_region)
                .build(),
            KeyValuePair::builder()
                .name("AWS_ENDPOINT_URL")
                .value(&self.files_endpoint)
                .build(),
            KeyValuePair::builder()
                .name("MASK_SIZE")
                .value(mask_size.to_string())
                .build(),
            KeyValuePair::builder()
                .name("DATASET_URL")
                .value(dataset_url)
                .build(),
            KeyValuePair::builder()
                .name("RESULT_URL")
                .value(result_url)
                .build(),
        ];

        let container_overrides = ContainerOverrides::builder()
            .command("bin/process")
            .set_environment(Some(envs))
            .build();

        let output = self
            .client
            .submit_job()
            .job_name(job_name)
            .job_queue(&self.job_queue)
            .job_definition("treemap-extractor")
            .container_overrides(container_overrides)
            .send()
            .await
            .map_err(|e| {
                error!("Error submitting batch job {job_name}: {e}");
                Error::Config(format!("Failed to submit batch job: {e}"))
            })?;

        let arn = output.job_arn().ok_or_else(|| {
            Error::Config("Batch job submission did not return job ARN".to_string())
        })?;

        Ok(arn.to_string())
    }

    pub async fn get_job_status(&self, arn: &str) -> Result<JobStatus> {
        let output = self
            .client
            .describe_jobs()
            .jobs(arn)
            .send()
            .await
            .map_err(|e| {
                error!("Error describing batch job {arn}: {e}");
                Error::Config(format!("Failed to describe batch job: {e}"))
            })?;

        let job = output
            .jobs()
            .first()
            .ok_or_else(|| Error::Config(format!("Batch job not found: {arn}")))?;

        let status = job
            .status()
            .map(|s| s.as_str().to_string())
            .unwrap_or_else(|| "UNKNOWN".to_string());

        let status_reason = job.status_reason().map(|s| s.to_string());

        let log_stream = job
            .container()
            .and_then(|container| container.log_stream_name())
            .map(str::to_string);

        let mut total_ms: i64 = 0;
        let raw_attempts = job.attempts();
        let mut attempts = Vec::with_capacity(raw_attempts.len());

        if !raw_attempts.is_empty() {
            let len = raw_attempts.len();

            for (idx, attempt) in raw_attempts.iter().enumerate() {
                let start = attempt.started_at();
                let mut stop = attempt.stopped_at();

                if stop.is_none() && idx == len - 1 {
                    stop = job.stopped_at();
                }

                if let (Some(start), Some(stop)) = (start, stop) {
                    if stop > start {
                        total_ms += stop - start;
                    }
                }

                let container_instance_arn = attempt
                    .container()
                    .and_then(|c| c.container_instance_arn())
                    .map(str::to_string);

                attempts.push(
                    self.build_attempt(container_instance_arn, start, stop)
                        .await,
                );
            }
        } else if let (Some(start), Some(stop)) = (job.started_at(), job.stopped_at()) {
            if stop > start {
                total_ms += stop - start;
            }

            let container_instance_arn = job
                .container()
                .and_then(|c| c.container_instance_arn())
                .map(str::to_string);

            attempts.push(
                self.build_attempt(container_instance_arn, Some(start), Some(stop))
                    .await,
            );
        }

        let running_time = (total_ms.max(0) as f64 / 1000.0).round() as u64;

        Ok(JobStatus {
            status,
            status_reason,
            running_time,
            log_stream,
            attempts,
        })
    }

    async fn build_attempt(
        &self,
        container_instance_arn: Option<String>,
        started_at: Option<i64>,
        stopped_at: Option<i64>,
    ) -> BatchAttempt {
        let instance_type = match container_instance_arn.as_deref() {
            Some(ci_arn) => self.resolve_instance_type(ci_arn).await,
            None => None,
        };

        let hourly_rate_usd = match instance_type.as_deref() {
            Some(it) => self.resolve_hourly_rate(it).await,
            None => None,
        };

        BatchAttempt {
            container_instance_arn,
            instance_type,
            hourly_rate_usd,
            started_at,
            stopped_at,
            running_time: compute_attempt_running_time(started_at, stopped_at),
            cost_micro_usd: 0,
            cost_recorded: false,
        }
    }

    async fn resolve_instance_type(&self, container_instance_arn: &str) -> Option<String> {
        {
            let cache = self.container_instance_types.read().await;

            if let Some(instance_type) = cache.get(container_instance_arn) {
                return Some(instance_type.clone());
            }
        }

        let mut req = self
            .ecs_client
            .describe_container_instances()
            .container_instances(container_instance_arn);

        if let Some(cluster) = extract_cluster_from_container_instance_arn(container_instance_arn) {
            req = req.cluster(cluster);
        }

        let output = match req.send().await {
            Ok(output) => output,
            Err(e) => {
                warn!("Failed to describe ECS container instance {container_instance_arn}: {e}");
                return None;
            }
        };

        let instance_type = output
            .container_instances()
            .first()
            .and_then(|ci| {
                ci.attributes()
                    .iter()
                    .find(|attr| attr.name() == "ecs.instance-type")
                    .and_then(|attr| attr.value())
            })
            .map(str::to_string);

        if let Some(ref it) = instance_type {
            let mut cache = self.container_instance_types.write().await;
            cache.insert(container_instance_arn.to_string(), it.clone());
        } else {
            warn!("ECS container instance {container_instance_arn} has no ecs.instance-type attribute");
        }

        instance_type
    }

    async fn resolve_hourly_rate(&self, instance_type: &str) -> Option<f64> {
        {
            let cache = self.instance_hourly_rates.read().await;

            if let Some(&rate) = cache.get(instance_type) {
                return Some(rate);
            }
        }

        let filters = match build_ec2_pricing_filters(instance_type, &self.aws_region) {
            Ok(filters) => filters,
            Err(e) => {
                warn!("Failed to build pricing filters for {instance_type}: {e}");
                return None;
            }
        };

        let output = match self
            .pricing_client
            .get_products()
            .service_code("AmazonEC2")
            .set_filters(Some(filters))
            .max_results(1)
            .send()
            .await
        {
            Ok(output) => output,
            Err(e) => {
                warn!(
                    "Failed to query AWS Pricing for {instance_type} in {}: {e}",
                    self.aws_region
                );
                return None;
            }
        };

        let rate = output
            .price_list()
            .first()
            .and_then(|json| parse_on_demand_hourly_rate_usd(json));

        if let Some(rate) = rate {
            let mut cache = self.instance_hourly_rates.write().await;
            cache.insert(instance_type.to_string(), rate);
        } else {
            warn!(
                "No On-Demand hourly rate found in AWS Pricing for {instance_type} in {}",
                self.aws_region
            );
        }

        rate
    }
}

impl Injectable for BatchClient {
    fn inject(_ctx: &dyn Context) -> Result<Self> {
        Self::new()
    }
}

fn build_ec2_pricing_filters(instance_type: &str, region: &str) -> Result<Vec<Filter>> {
    let pairs = [
        ("instanceType", instance_type),
        ("regionCode", region),
        ("operatingSystem", "Linux"),
        ("tenancy", "Shared"),
        ("preInstalledSw", "NA"),
        ("capacitystatus", "Used"),
    ];

    pairs
        .into_iter()
        .map(|(field, value)| {
            Filter::builder()
                .r#type(FilterType::TermMatch)
                .field(field)
                .value(value)
                .build()
                .map_err(|e| Error::Config(format!("Failed to build pricing filter {field}: {e}")))
        })
        .collect()
}

/// Extract the ECS cluster name from a container instance ARN, if present.
pub(crate) fn extract_cluster_from_container_instance_arn(arn: &str) -> Option<&str> {
    let (_, rest) = arn.split_once("container-instance/")?;
    let (cluster, _) = rest.split_once('/')?;

    if cluster.is_empty() {
        None
    } else {
        Some(cluster)
    }
}

/// Compute attempt duration in whole seconds from millisecond timestamps.
pub(crate) fn compute_attempt_running_time(
    started_at: Option<i64>,
    stopped_at: Option<i64>,
) -> u64 {
    match (started_at, stopped_at) {
        (Some(start), Some(stop)) if stop > start => {
            ((stop - start) as f64 / 1000.0).round() as u64
        }
        _ => 0,
    }
}

/// Parse the USD per-hour On-Demand rate from an AWS Pricing `GetProducts` JSON string.
pub(crate) fn parse_on_demand_hourly_rate_usd(price_json: &str) -> Option<f64> {
    let root: serde_json::Value = serde_json::from_str(price_json).ok()?;
    let on_demand = root.get("terms")?.get("OnDemand")?.as_object()?;

    for offer in on_demand.values() {
        let Some(dimensions) = offer.get("priceDimensions").and_then(|d| d.as_object()) else {
            continue;
        };

        for dim in dimensions.values() {
            let unit = dim.get("unit").and_then(|u| u.as_str()).unwrap_or("");

            if !unit.is_empty() && unit != "Hrs" {
                continue;
            }

            let Some(usd_str) = dim
                .get("pricePerUnit")
                .and_then(|p| p.get("USD"))
                .and_then(|u| u.as_str())
            else {
                continue;
            };

            if let Ok(rate) = usd_str.parse::<f64>() {
                if rate.is_finite() && rate > 0.0 {
                    return Some(rate);
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_cluster_from_container_instance_arn() {
        assert_eq!(
            extract_cluster_from_container_instance_arn(
                "arn:aws:ecs:us-east-1:123456789012:container-instance/treemap-cluster/abcdef123456"
            ),
            Some("treemap-cluster")
        );

        assert_eq!(
            extract_cluster_from_container_instance_arn(
                "arn:aws:ecs:us-east-1:123456789012:container-instance/abcdef123456"
            ),
            None
        );

        assert_eq!(
            extract_cluster_from_container_instance_arn("not-an-arn"),
            None
        );
    }

    #[test]
    fn test_compute_attempt_running_time() {
        assert_eq!(compute_attempt_running_time(Some(1_000), Some(61_400)), 60);
        assert_eq!(compute_attempt_running_time(Some(1_000), Some(61_600)), 61);
        assert_eq!(compute_attempt_running_time(Some(5_000), Some(5_000)), 0);
        assert_eq!(compute_attempt_running_time(Some(5_000), None), 0);
        assert_eq!(compute_attempt_running_time(None, Some(5_000)), 0);
    }

    #[test]
    fn test_parse_on_demand_hourly_rate_usd() {
        let sample = r#"{
            "product": { "sku": "ABC" },
            "terms": {
                "OnDemand": {
                    "ABC.JRTCKXETXF": {
                        "priceDimensions": {
                            "ABC.JRTCKXETXF.6YS6EN2CT7": {
                                "unit": "Hrs",
                                "pricePerUnit": { "USD": "0.5260000000" }
                            }
                        }
                    }
                }
            }
        }"#;

        assert_eq!(parse_on_demand_hourly_rate_usd(sample), Some(0.526));
    }

    #[test]
    fn test_parse_on_demand_hourly_rate_usd_invalid() {
        assert_eq!(parse_on_demand_hourly_rate_usd("not-json"), None);
        assert_eq!(parse_on_demand_hourly_rate_usd(r#"{"terms":{}}"#), None);

        let zero_rate = r#"{
            "terms": {
                "OnDemand": {
                    "A": {
                        "priceDimensions": {
                            "B": { "unit": "Hrs", "pricePerUnit": { "USD": "0.0000000000" } }
                        }
                    }
                }
            }
        }"#;

        assert_eq!(parse_on_demand_hourly_rate_usd(zero_rate), None);
    }
}
