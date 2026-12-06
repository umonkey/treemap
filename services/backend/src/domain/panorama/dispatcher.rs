use super::models::{Panorama, PanoramaStatus};
use super::repository::PanoramaRepository;
use super::service::PanoramaService;
use crate::domain::batch::{BatchAttempt, BatchJob, BatchJobRepository};
use crate::domain::comment::{CommentEntity, CommentService};
use crate::domain::cost::{
    usd_to_micro_usd, CostRepository, COST_ENTITY_PANORAMA, COST_REASON_PANORAMA_PROCESSING,
};
use crate::domain::email::EmailService;
use crate::domain::user::UserService;
use crate::infra::batch::{BatchClient, JobStatus};
use crate::infra::storage::{PanoramaBucket, PanoramaSourceBucket};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
use serde_json::json;
use std::sync::Arc;

pub struct PanoramaDispatcher {
    repo: Arc<PanoramaRepository>,
    service: Arc<PanoramaService>,
    storage: Arc<PanoramaSourceBucket>,
    panoramas: Arc<PanoramaBucket>,
    batch: Arc<BatchClient>,
    batch_jobs: Arc<BatchJobRepository>,
    costs: Arc<CostRepository>,
    users: Arc<UserService>,
    email: Arc<EmailService>,
    comments: Arc<CommentService>,
}

impl PanoramaDispatcher {
    pub async fn start_processing(&self, id: u64) -> Result<Panorama> {
        let mut panorama = self.service.get_panorama(id).await?;

        if panorama.status != PanoramaStatus::NeedsProcessing {
            log::warn!(
                "Cannot start processing for panorama {}: status is {:?}",
                id,
                panorama.status
            );
            return Ok(panorama);
        }

        if let Some(arn) = &panorama.processing_arn {
            log::warn!("Panorama {} already has a processing ARN: {}", id, arn);
            panorama.status = PanoramaStatus::NeedsProcessingFinish;
            self.repo.update(id, &panorama).await?;
            return Ok(panorama);
        }

        let dataset_url = format!("s3://{}/{}/", self.storage.name(), id);
        let result_url = format!("s3://{}/{}/", self.panoramas.name(), id);
        let job_name = format!("extract-{id}");
        let mask_size = 0.2;

        let arn = self
            .batch
            .extract(&job_name, mask_size, &dataset_url, &result_url)
            .await?;

        log::info!("Assigned processing ARN {} to panorama {}", arn, id);

        let now = get_timestamp();

        if let Ok(job_id) = get_unique_id() {
            let batch_job = BatchJob {
                id: job_id,
                instance_id: panorama.instance_id,
                entity_type: COST_ENTITY_PANORAMA.to_string(),
                entity_id: panorama.id,
                job_arn: arn.clone(),
                status: "SUBMITTED".to_string(),
                status_reason: None,
                running_time: 0,
                cost_micro_usd: 0,
                cost_recorded: false,
                attempts_json: "[]".to_string(),
                created_at: now,
                updated_at: now,
            };

            if let Err(e) = self.batch_jobs.add(&batch_job).await {
                log::warn!(
                    "Failed to persist batch job {} for panorama {}: {e}",
                    arn,
                    id
                );
            }
        }

        panorama.processing_arn = Some(arn);
        panorama.processing_status = Some("SUBMITTED".to_string());
        panorama.status = PanoramaStatus::NeedsProcessingFinish;

        let file_size = self.calculate_size(id).await?;
        panorama.file_size = Some(file_size);

        self.repo.update(id, &panorama).await?;

        Ok(panorama)
    }

    pub async fn check_processing_status(&self, panorama: &mut Panorama) -> Result<()> {
        let arn = match &panorama.processing_arn {
            Some(arn) => arn.clone(),
            None => {
                return Err(Error::PanoramaFailure(
                    "Processing ARN is missing".to_string(),
                ));
            }
        };

        let status = panorama.processing_status.as_deref().unwrap_or("");

        if status == "SUCCEEDED" || status == "FAILED" {
            return Ok(());
        }

        let job_status = self.batch.get_job_status(&arn).await.map_err(|e| {
            log::error!("Error getting processing status for {arn}: {e}");
            e
        })?;

        record_batch_job_and_costs(
            &self.batch_jobs,
            &self.costs,
            panorama.instance_id,
            panorama.id,
            &arn,
            &job_status,
        )
        .await?;

        let new_status = job_status.status;
        let status_reason = job_status.status_reason;
        let running_time = job_status.running_time;
        let log_stream = job_status.log_stream;

        if new_status == status {
            return Ok(());
        }

        log::info!(
            "Panorama {} processing status changed from {} to {}",
            panorama.id,
            status,
            new_status
        );

        panorama.processing_status = Some(new_status.clone());

        if new_status == "SUCCEEDED" || new_status == "FAILED" {
            let current_time = panorama.processing_time.unwrap_or(0);
            panorama.processing_time = Some(current_time + running_time);
        }

        if new_status == "SUCCEEDED" {
            self.pull_panoramas_images(panorama).await?;
            self.delete_temporary_files(panorama.id).await?;
            let file_size = self.calculate_size(panorama.id).await?;
            panorama.file_size = Some(file_size);

            panorama.status = PanoramaStatus::Success;

            let processing_time_hours = panorama.processing_time.unwrap_or(0) as f64 / 3600.0;
            let file_size_gb = (panorama.file_size.unwrap_or(0) as f64 / (1024.0 * 1024.0 * 1024.0))
                .round() as u64;

            self.notify_user(
                panorama.created_by,
                "panorama_ready",
                json!({
                    "panorama_id": panorama.id,
                    "name": panorama.title,
                    "processing_time_hours": format!("{:.1}", processing_time_hours),
                    "file_size_gb": file_size_gb,
                }),
            )
            .await;

            log::info!(
                "Panorama {} status changed to {}.",
                panorama.id,
                panorama.status
            );
        } else if new_status == "FAILED" {
            let file_size = self.calculate_size(panorama.id).await?;
            panorama.file_size = Some(file_size);
        }

        let panorama_id = panorama.id;
        let succeeded = new_status == "SUCCEEDED";

        self.repo.update(panorama_id, panorama).await?;

        if new_status == "SUCCEEDED" || new_status == "FAILED" {
            match &log_stream {
                Some(log_stream) => {
                    if let Err(e) = self
                        .service
                        .schedule_log_download(panorama_id, log_stream)
                        .await
                    {
                        log::error!(
                            "Failed to schedule log download for panorama {panorama_id}: {e}"
                        );
                    }
                }

                None => {
                    log::warn!(
                        "Panorama {panorama_id} job {arn} has no log stream, skipping log download."
                    );
                }
            }
        }

        if succeeded {
            self.add_system_comment(
                panorama.instance_id,
                panorama_id,
                "Processing finished successfully.",
            )
            .await;
            self.service.schedule_stats_refresh(panorama_id).await?;
        }

        if new_status == "FAILED" {
            let msg = status_reason.unwrap_or_else(|| "Processing job failed".to_string());
            self.notify_user(
                panorama.created_by,
                "panorama_processing_failed",
                json!({ "panorama_id": panorama.id, "name": panorama.title, "reason": msg }),
            )
            .await;
            return Err(Error::PanoramaFailure(msg));
        }

        Ok(())
    }

    /// Records the outcome of a processing run on the panorama thread.
    ///
    /// Best-effort: a failed insert is logged and never changes the job result.
    async fn add_system_comment(&self, instance_id: u64, panorama_id: u64, message: &str) {
        if let Err(e) = self
            .comments
            .add_comment(
                instance_id,
                CommentEntity::Panorama,
                panorama_id,
                None,
                message,
            )
            .await
        {
            log::error!("Failed to add system comment to panorama {panorama_id}: {e}");
        }
    }

    async fn delete_temporary_files(&self, id: u64) -> Result<()> {
        let prefix = format!("{}/", id);
        let source_files = self.storage.list_files(&prefix).await?;

        let filtered_source_files: Vec<String> = source_files
            .into_iter()
            .filter(|file| !file.path.ends_with(".mp4") && !file.path.ends_with(".gpx"))
            .map(|file| file.path)
            .collect();

        let count = filtered_source_files.len();

        if !filtered_source_files.is_empty() {
            self.storage.delete_files(&filtered_source_files).await?;
        }
        log::info!(
            "Deleted {} temporary files from storage bucket for panorama {}",
            count,
            id
        );

        Ok(())
    }

    pub async fn calculate_size(&self, id: u64) -> Result<u64> {
        let prefix = format!("{}/", id);
        let source_files = self.storage.list_files(&prefix).await?;
        let panorama_files = self.panoramas.list_files(&prefix).await?;

        let total_size = source_files.iter().map(|f| f.size).sum::<u64>()
            + panorama_files.iter().map(|f| f.size).sum::<u64>();

        Ok(total_size)
    }

    pub async fn scan_panoramas(&self) -> Result<()> {
        let panoramas = self.repo.all().await?;

        for mut panorama in panoramas {
            if panorama.file_size.unwrap_or(0) == 0 {
                let size = self.calculate_size(panorama.id).await?;
                panorama.file_size = Some(size);
                self.repo.update(panorama.id, &panorama).await?;
                log::info!(
                    "Panorama {} file size calculated: {} bytes",
                    panorama.id,
                    size
                );
            }
        }

        Ok(())
    }

    async fn notify_user(&self, user_id: u64, template: &str, data: serde_json::Value) {
        match self.users.get_user(user_id).await {
            Ok(user) => {
                if !user.email.is_empty() {
                    if let Err(e) = self.email.enqueue(&user.email, template, &data).await {
                        log::error!("Failed to queue email notification: {e}");
                    }
                }
            }
            Err(e) => {
                log::warn!("Could not retrieve user {user_id} email for notification: {e}");
            }
        }
    }

    async fn pull_panoramas_images(&self, panorama: &mut Panorama) -> Result<()> {
        let path = format!("{}/images.json", panorama.id);

        let data = self.panoramas.read_file(&path).await?;

        let images_source: Vec<super::models::PanoramaImageSource> = serde_json::from_slice(&data)
            .map_err(|e| Error::PanoramaFailure(format!("JSON error: {e}")))?;

        let mut images = Vec::new();

        for src in images_source {
            images.push(super::models::PanoramaImage {
                id: get_unique_id()?,
                panorama_id: panorama.id,
                filename: src.filename,
                lat: src.latitude,
                lng: src.longitude,
                heading: src.heading,
                pitch: src.pitch,
                roll: src.roll,
                hidden: false,
            });
        }

        let repo = self.repo.transact().await?;

        repo.delete_images(panorama.id).await?;

        repo.add_images(&images).await?;

        repo.commit().await?;

        panorama.image_count = images.len() as i32;

        Ok(())
    }

    /// Find all panoramas and see if any of them needs work.
    pub async fn process_draft_panoramas(&self) -> Result<()> {
        log::info!("Starting to look for panoramas...");

        for _ in 0..1000 {
            let panoramas = self.repo.all().await?;

            for mut panorama in panoramas {
                let result = match panorama.status {
                    PanoramaStatus::NeedsCleanRestart => {
                        let hints_count =
                            self.repo.delete_hints_by_panorama_id(panorama.id).await?;
                        log::info!("Deleted {} hints for panorama {}", hints_count, panorama.id);

                        let images_count = self.repo.delete_images(panorama.id).await?;
                        log::info!(
                            "Deleted {} images for panorama {}",
                            images_count,
                            panorama.id
                        );

                        self.delete_temporary_files(panorama.id).await?;

                        let file_size = self.calculate_size(panorama.id).await?;
                        panorama.file_size = Some(file_size);

                        panorama.status = PanoramaStatus::NeedsProcessing;
                        self.repo.update(panorama.id, &panorama).await?;
                        Ok(())
                    }
                    PanoramaStatus::NeedsProcessing => {
                        self.start_processing(panorama.id).await.map(|_| ())
                    }
                    PanoramaStatus::NeedsProcessingFinish => {
                        self.check_processing_status(&mut panorama).await
                    }
                    _ => Ok(()),
                };

                if let Err(e) = result {
                    log::error!("Error processing panorama {}: {e}", panorama.id);
                    if let Error::PanoramaFailure(msg) = &e {
                        panorama.status = PanoramaStatus::Failure;
                        if let Err(update_err) = self.repo.update(panorama.id, &panorama).await {
                            log::error!(
                                "Failed to update panorama {} failure status: {update_err}",
                                panorama.id
                            );
                        } else {
                            self.add_system_comment(
                                panorama.instance_id,
                                panorama.id,
                                &format!("Processing failed: {msg}"),
                            )
                            .await;
                        }
                    }
                }
            }

            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }

        Ok(())
    }
}

impl Injectable for PanoramaDispatcher {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            repo: Arc::new(ctx.build::<PanoramaRepository>()?),
            service: Arc::new(ctx.build::<PanoramaService>()?),
            storage: ctx.panoramas_source(),
            panoramas: ctx.panoramas(),
            batch: ctx.batch(),
            batch_jobs: Arc::new(ctx.build::<BatchJobRepository>()?),
            costs: Arc::new(ctx.build::<CostRepository>()?),
            users: Arc::new(ctx.build::<UserService>()?),
            email: Arc::new(ctx.build::<EmailService>()?),
            comments: Arc::new(ctx.build::<CommentService>()?),
        })
    }
}

fn calculate_attempt_cost_micro_usd(running_time_secs: u64, hourly_rate_usd: f64) -> u64 {
    if running_time_secs == 0 || !hourly_rate_usd.is_finite() || hourly_rate_usd <= 0.0 {
        return 0;
    }

    let usd = hourly_rate_usd * (running_time_secs as f64 / 3600.0);

    usd_to_micro_usd(usd)
}

fn merge_attempts(existing: &[BatchAttempt], latest: &[BatchAttempt]) -> Vec<BatchAttempt> {
    latest
        .iter()
        .enumerate()
        .map(|(idx, attempt)| {
            let mut merged = attempt.clone();

            if let Some(prev) = existing.get(idx) {
                if merged.container_instance_arn.is_none() {
                    merged.container_instance_arn = prev.container_instance_arn.clone();
                }

                if merged.instance_type.is_none() {
                    merged.instance_type = prev.instance_type.clone();
                }

                if merged.hourly_rate_usd.is_none() {
                    merged.hourly_rate_usd = prev.hourly_rate_usd;
                }

                merged.cost_recorded = prev.cost_recorded;

                if prev.cost_recorded {
                    merged.cost_micro_usd = prev.cost_micro_usd;
                }
            }

            merged
        })
        .collect()
}

/// Sync `aws_batch_jobs` and record per-attempt costs into `costs`.
///
/// Fails with a retryable error if a finished attempt with non-zero runtime
/// is missing an AWS Pricing hourly rate or if cost persistence fails.
async fn record_batch_job_and_costs(
    batch_jobs: &BatchJobRepository,
    costs: &CostRepository,
    instance_id: u64,
    panorama_id: u64,
    job_arn: &str,
    job_status: &JobStatus,
) -> Result<()> {
    let now = get_timestamp();

    let (is_new, mut batch_job) = match batch_jobs.get_by_job_arn(job_arn).await {
        Ok(Some(existing)) => (false, existing),
        Ok(None) => {
            let id = get_unique_id()?;

            (
                true,
                BatchJob {
                    id,
                    instance_id,
                    entity_type: COST_ENTITY_PANORAMA.to_string(),
                    entity_id: panorama_id,
                    job_arn: job_arn.to_string(),
                    status: job_status.status.clone(),
                    status_reason: job_status.status_reason.clone(),
                    running_time: job_status.running_time,
                    cost_micro_usd: 0,
                    cost_recorded: false,
                    attempts_json: "[]".to_string(),
                    created_at: now,
                    updated_at: now,
                },
            )
        }
        Err(e) => return Err(e),
    };

    let existing_attempts = match batch_job.attempts() {
        Ok(attempts) => attempts,
        Err(e) => {
            log::warn!("Failed to parse attempts_json for batch job {job_arn}: {e}");
            Vec::new()
        }
    };

    let mut merged_attempts = merge_attempts(&existing_attempts, &job_status.attempts);
    let job_finished = job_status.status == "SUCCEEDED" || job_status.status == "FAILED";
    let mut pending_error: Option<Error> = None;

    for attempt in &mut merged_attempts {
        let attempt_stopped = attempt.stopped_at.is_some() || job_finished;

        if !attempt_stopped || attempt.cost_recorded || attempt.running_time == 0 {
            continue;
        }

        let Some(rate) = attempt.hourly_rate_usd else {
            pending_error.get_or_insert_with(|| {
                Error::Config(format!(
                    "Missing AWS Pricing hourly rate for panorama {panorama_id} batch job {job_arn}"
                ))
            });
            continue;
        };

        let cost_micro_usd = calculate_attempt_cost_micro_usd(attempt.running_time, rate);

        match costs
            .record(
                instance_id,
                cost_micro_usd,
                COST_REASON_PANORAMA_PROCESSING,
                Some(COST_ENTITY_PANORAMA),
                Some(panorama_id),
            )
            .await
        {
            Ok(_) => {
                attempt.cost_micro_usd = cost_micro_usd;
                attempt.cost_recorded = true;
            }
            Err(e) => {
                pending_error.get_or_insert(e);
            }
        }
    }

    if merged_attempts.is_empty()
        && job_finished
        && !batch_job.cost_recorded
        && job_status.running_time > 0
    {
        pending_error.get_or_insert_with(|| {
            Error::Config(format!(
                "Missing attempt pricing info for panorama {panorama_id} batch job {job_arn}"
            ))
        });
    }

    batch_job.cost_micro_usd = merged_attempts.iter().map(|a| a.cost_micro_usd).sum();
    batch_job.cost_recorded = job_finished
        && !merged_attempts.is_empty()
        && merged_attempts
            .iter()
            .all(|a| a.running_time == 0 || a.cost_recorded);

    batch_job.status = job_status.status.clone();
    batch_job.status_reason = job_status.status_reason.clone();
    batch_job.running_time = job_status.running_time;
    batch_job.updated_at = now;

    batch_job.set_attempts(&merged_attempts)?;

    if is_new {
        batch_jobs.add(&batch_job).await?;
    } else {
        batch_jobs.update(batch_job.id, &batch_job).await?;
    }

    if let Some(err) = pending_error {
        return Err(err);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{AppState, ContextExt};

    async fn setup_repos() -> (Arc<BatchJobRepository>, Arc<CostRepository>) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let batch_jobs = Arc::new(
            state
                .build::<BatchJobRepository>()
                .expect("Error creating batch job repository."),
        );
        let costs = Arc::new(
            state
                .build::<CostRepository>()
                .expect("Error creating cost repository."),
        );

        (batch_jobs, costs)
    }

    #[test]
    fn test_calculate_attempt_cost_micro_usd() {
        assert_eq!(calculate_attempt_cost_micro_usd(3600, 0.40), 400_000);
        assert_eq!(calculate_attempt_cost_micro_usd(1800, 0.526), 263_000);
        assert_eq!(calculate_attempt_cost_micro_usd(0, 0.40), 0);
        assert_eq!(calculate_attempt_cost_micro_usd(100, -1.0), 0);
        assert_eq!(calculate_attempt_cost_micro_usd(100, f64::NAN), 0);
    }

    #[test]
    fn test_merge_attempts_preserves_resolved_pricing_and_recorded_flag() {
        let existing = vec![BatchAttempt {
            container_instance_arn: Some("ci-1".to_string()),
            instance_type: Some("g4dn.xlarge".to_string()),
            hourly_rate_usd: Some(0.526),
            started_at: Some(1_000),
            stopped_at: None,
            running_time: 0,
            cost_micro_usd: 0,
            cost_recorded: false,
        }];

        let latest = vec![BatchAttempt {
            container_instance_arn: Some("ci-1".to_string()),
            instance_type: None,
            hourly_rate_usd: None,
            started_at: Some(1_000),
            stopped_at: Some(1_801_000),
            running_time: 1800,
            cost_micro_usd: 0,
            cost_recorded: false,
        }];

        let merged = merge_attempts(&existing, &latest);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].instance_type.as_deref(), Some("g4dn.xlarge"));
        assert_eq!(merged[0].hourly_rate_usd, Some(0.526));
        assert_eq!(merged[0].running_time, 1800);
    }

    #[tokio::test]
    async fn test_record_batch_job_and_costs_retry_and_idempotency() {
        let (batch_jobs, costs) = setup_repos().await;

        let panorama_id = 555;
        let instance_id = 77;
        let arn = "arn:aws:batch:us-east-1:123:job/pano-555";

        // Poll 1: RUNNING on attempt 0 with resolved pricing.
        let status_running = JobStatus {
            status: "RUNNING".to_string(),
            status_reason: None,
            running_time: 0,
            log_stream: None,
            attempts: vec![BatchAttempt {
                container_instance_arn: Some("ci-1".to_string()),
                instance_type: Some("g4dn.xlarge".to_string()),
                hourly_rate_usd: Some(0.526),
                started_at: Some(1_000),
                stopped_at: None,
                running_time: 0,
                cost_micro_usd: 0,
                cost_recorded: false,
            }],
        };

        record_batch_job_and_costs(
            &batch_jobs,
            &costs,
            instance_id,
            panorama_id,
            arn,
            &status_running,
        )
        .await
        .expect("running poll succeeds");

        let recorded_costs = costs.list_by_instance(77).await.expect("list costs");
        assert!(recorded_costs.is_empty());

        let saved_job = batch_jobs
            .get_by_job_arn(arn)
            .await
            .expect("get job")
            .expect("job exists");
        assert!(!saved_job.cost_recorded);
        assert_eq!(
            saved_job.attempts().expect("attempts")[0].hourly_rate_usd,
            Some(0.526)
        );

        // Poll 2: Attempt 0 stopped (spot interruption) without ECS info on poll 2, attempt 1 running.
        let status_retry = JobStatus {
            status: "RUNNING".to_string(),
            status_reason: None,
            running_time: 1800,
            log_stream: None,
            attempts: vec![
                BatchAttempt {
                    container_instance_arn: Some("ci-1".to_string()),
                    instance_type: None,
                    hourly_rate_usd: None,
                    started_at: Some(1_000),
                    stopped_at: Some(1_801_000),
                    running_time: 1800,
                    cost_micro_usd: 0,
                    cost_recorded: false,
                },
                BatchAttempt {
                    container_instance_arn: Some("ci-2".to_string()),
                    instance_type: Some("g4dn.xlarge".to_string()),
                    hourly_rate_usd: Some(0.526),
                    started_at: Some(1_900_000),
                    stopped_at: None,
                    running_time: 0,
                    cost_micro_usd: 0,
                    cost_recorded: false,
                },
            ],
        };

        record_batch_job_and_costs(
            &batch_jobs,
            &costs,
            instance_id,
            panorama_id,
            arn,
            &status_retry,
        )
        .await
        .expect("retry poll succeeds");

        let recorded_costs = costs.list_by_instance(77).await.expect("list costs");
        assert_eq!(recorded_costs.len(), 1);
        assert_eq!(recorded_costs[0].cost_micro_usd, 263_000);
        assert_eq!(recorded_costs[0].reason, COST_REASON_PANORAMA_PROCESSING);
        assert_eq!(
            recorded_costs[0].entity_type.as_deref(),
            Some(COST_ENTITY_PANORAMA)
        );
        assert_eq!(recorded_costs[0].entity_id, Some(555));

        // Poll 3: SUCCEEDED; attempt 0 must not be double-recorded, attempt 1 uses preserved rate.
        let status_done = JobStatus {
            status: "SUCCEEDED".to_string(),
            status_reason: None,
            running_time: 5400,
            log_stream: None,
            attempts: vec![
                BatchAttempt {
                    container_instance_arn: Some("ci-1".to_string()),
                    instance_type: None,
                    hourly_rate_usd: None,
                    started_at: Some(1_000),
                    stopped_at: Some(1_801_000),
                    running_time: 1800,
                    cost_micro_usd: 0,
                    cost_recorded: false,
                },
                BatchAttempt {
                    container_instance_arn: Some("ci-2".to_string()),
                    instance_type: None,
                    hourly_rate_usd: None,
                    started_at: Some(1_900_000),
                    stopped_at: Some(5_500_000),
                    running_time: 3600,
                    cost_micro_usd: 0,
                    cost_recorded: false,
                },
            ],
        };

        record_batch_job_and_costs(
            &batch_jobs,
            &costs,
            instance_id,
            panorama_id,
            arn,
            &status_done,
        )
        .await
        .expect("terminal poll succeeds");

        // Re-running on same terminal status must be a no-op for costs.
        record_batch_job_and_costs(
            &batch_jobs,
            &costs,
            instance_id,
            panorama_id,
            arn,
            &status_done,
        )
        .await
        .expect("repeat terminal poll succeeds");

        let recorded_costs = costs.list_by_instance(77).await.expect("list costs");
        assert_eq!(recorded_costs.len(), 2);
        assert_eq!(recorded_costs[0].cost_micro_usd, 263_000);
        assert_eq!(recorded_costs[1].cost_micro_usd, 526_000);

        let final_job = batch_jobs
            .get_by_job_arn(arn)
            .await
            .expect("get final job")
            .expect("final job exists");
        assert!(final_job.cost_recorded);
        assert_eq!(final_job.cost_micro_usd, 263_000 + 526_000);
        assert_eq!(final_job.status, "SUCCEEDED");
    }

    #[tokio::test]
    async fn test_record_batch_job_and_costs_fails_without_price_and_retries() {
        let (batch_jobs, costs) = setup_repos().await;

        let panorama_id = 556;
        let instance_id = 78;
        let arn = "arn:aws:batch:us-east-1:123:job/pano-556";

        let status_missing_price = JobStatus {
            status: "FAILED".to_string(),
            status_reason: Some("Out of memory".to_string()),
            running_time: 3600,
            log_stream: None,
            attempts: vec![BatchAttempt {
                container_instance_arn: Some("ci-3".to_string()),
                instance_type: Some("g4dn.xlarge".to_string()),
                hourly_rate_usd: None,
                started_at: Some(1_000),
                stopped_at: Some(3_601_000),
                running_time: 3600,
                cost_micro_usd: 0,
                cost_recorded: false,
            }],
        };

        let err = record_batch_job_and_costs(
            &batch_jobs,
            &costs,
            instance_id,
            panorama_id,
            arn,
            &status_missing_price,
        )
        .await
        .expect_err("missing price must fail so dispatcher retries");
        assert!(matches!(err, Error::Config(_)));

        let recorded_costs = costs.list_by_instance(78).await.expect("list costs");
        assert!(recorded_costs.is_empty());

        let saved_job = batch_jobs
            .get_by_job_arn(arn)
            .await
            .expect("get saved job")
            .expect("saved job exists");
        assert!(!saved_job.cost_recorded);

        // Retry once AWS Pricing returns the rate.
        let status_with_price = JobStatus {
            status: "FAILED".to_string(),
            status_reason: Some("Out of memory".to_string()),
            running_time: 3600,
            log_stream: None,
            attempts: vec![BatchAttempt {
                container_instance_arn: Some("ci-3".to_string()),
                instance_type: Some("g4dn.xlarge".to_string()),
                hourly_rate_usd: Some(0.526),
                started_at: Some(1_000),
                stopped_at: Some(3_601_000),
                running_time: 3600,
                cost_micro_usd: 0,
                cost_recorded: false,
            }],
        };

        record_batch_job_and_costs(
            &batch_jobs,
            &costs,
            instance_id,
            panorama_id,
            arn,
            &status_with_price,
        )
        .await
        .expect("retry with price succeeds");

        let recorded_costs = costs.list_by_instance(78).await.expect("list costs");
        assert_eq!(recorded_costs.len(), 1);
        assert_eq!(recorded_costs[0].cost_micro_usd, 526_000);

        let final_job = batch_jobs
            .get_by_job_arn(arn)
            .await
            .expect("get final job")
            .expect("final job exists");
        assert!(final_job.cost_recorded);
        assert_eq!(final_job.cost_micro_usd, 526_000);
    }
}
