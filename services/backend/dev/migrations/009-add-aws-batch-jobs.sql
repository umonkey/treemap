CREATE TABLE IF NOT EXISTS `aws_batch_jobs` (
    `id` INTEGER PRIMARY KEY,
    `instance_id` INTEGER NOT NULL,
    `entity_type` TEXT NOT NULL,
    `entity_id` INTEGER NOT NULL,
    `job_arn` TEXT NOT NULL,
    `status` TEXT NOT NULL,
    `status_reason` TEXT,
    `running_time` INTEGER NOT NULL DEFAULT 0,
    `cost_micro_usd` INTEGER NOT NULL DEFAULT 0,
    `cost_recorded` INTEGER NOT NULL DEFAULT 0,
    `attempts_json` TEXT NOT NULL DEFAULT '[]',
    `created_at` INTEGER NOT NULL,
    `updated_at` INTEGER NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS `idx_aws_batch_jobs_job_arn`
    ON `aws_batch_jobs` (`job_arn`);

CREATE INDEX IF NOT EXISTS `idx_aws_batch_jobs_entity`
    ON `aws_batch_jobs` (`entity_type`, `entity_id`);

CREATE INDEX IF NOT EXISTS `idx_aws_batch_jobs_instance_created_at`
    ON `aws_batch_jobs` (`instance_id`, `created_at`);
