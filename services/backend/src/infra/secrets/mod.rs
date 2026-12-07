//! Unified environment and file-based configuration and secrets lookup.
//!
//! For each `EnvVar` key, `get_secret` checks `<KEY>_FILE` first (reading and
//! trimming the referenced file) and then falls back to `<KEY>` (reading and
//! trimming the environment variable). Empty values are treated as unset.

use crate::types::{Error, Result};
use log::warn;
use std::fmt::Display;
use std::fs;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnvVar {
    AppContact,
    AwsKey,
    AwsRegion,
    AwsSecret,
    BackupBucket,
    BatchJobQueue,
    BatchLogGroup,
    BotUserId,
    DataDir,
    Database,
    FileFolder,
    FileStorage,
    FilesBaseUrl,
    FilesBucket,
    FilesEndpoint,
    FilesKey,
    FilesRegion,
    FilesSecret,
    FromEmail,
    JwtSecret,
    OpenrouterApiKey,
    OpenrouterInterpretationModel,
    OpenrouterPhotoModel,
    OpenrouterTranscriptionModel,
    PanoramasBucket,
    PanoramasBucketUrl,
    PanoramasSourcesBucket,
    PayloadSize,
    ServerAddr,
    ServerPort,
    SmtpHost,
    SmtpPort,
    SmtpSecret,
    SmtpUser,
    SqlitePath,
    SqsKey,
    SqsSecret,
    SqsUrl,
    TursoToken,
    TursoUrl,
    WebsiteUrl,
    Workers,
}

impl EnvVar {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AppContact => "APP_CONTACT",
            Self::AwsKey => "AWS_KEY",
            Self::AwsRegion => "AWS_REGION",
            Self::AwsSecret => "AWS_SECRET",
            Self::BackupBucket => "BACKUP_BUCKET",
            Self::BatchJobQueue => "BATCH_JOB_QUEUE",
            Self::BatchLogGroup => "BATCH_LOG_GROUP",
            Self::BotUserId => "BOT_USER_ID",
            Self::DataDir => "DATA_DIR",
            Self::Database => "DATABASE",
            Self::FileFolder => "FILE_FOLDER",
            Self::FileStorage => "FILE_STORAGE",
            Self::FilesBaseUrl => "FILES_BASE_URL",
            Self::FilesBucket => "FILES_BUCKET",
            Self::FilesEndpoint => "FILES_ENDPOINT",
            Self::FilesKey => "FILES_KEY",
            Self::FilesRegion => "FILES_REGION",
            Self::FilesSecret => "FILES_SECRET",
            Self::FromEmail => "FROM_EMAIL",
            Self::JwtSecret => "JWT_SECRET",
            Self::OpenrouterApiKey => "OPENROUTER_API_KEY",
            Self::OpenrouterInterpretationModel => "OPENROUTER_INTERPRETATION_MODEL",
            Self::OpenrouterPhotoModel => "OPENROUTER_PHOTO_MODEL",
            Self::OpenrouterTranscriptionModel => "OPENROUTER_TRANSCRIPTION_MODEL",
            Self::PanoramasBucket => "PANORAMAS_BUCKET",
            Self::PanoramasBucketUrl => "PANORAMAS_BUCKET_URL",
            Self::PanoramasSourcesBucket => "PANORAMAS_SOURCES_BUCKET",
            Self::PayloadSize => "PAYLOAD_SIZE",
            Self::ServerAddr => "SERVER_ADDR",
            Self::ServerPort => "SERVER_PORT",
            Self::SmtpHost => "SMTP_HOST",
            Self::SmtpPort => "SMTP_PORT",
            Self::SmtpSecret => "SMTP_SECRET",
            Self::SmtpUser => "SMTP_USER",
            Self::SqlitePath => "SQLITE_PATH",
            Self::SqsKey => "SQS_KEY",
            Self::SqsSecret => "SQS_SECRET",
            Self::SqsUrl => "SQS_URL",
            Self::TursoToken => "TURSO_TOKEN",
            Self::TursoUrl => "TURSO_URL",
            Self::WebsiteUrl => "WEBSITE_URL",
            Self::Workers => "WORKERS",
        }
    }
}

pub fn get_secret(key: EnvVar) -> Option<String> {
    let name = key.as_str();
    let file_var = format!("{name}_FILE");

    if let Ok(path) = std::env::var(&file_var) {
        let path = path.trim();

        if !path.is_empty() {
            return match fs::read_to_string(path) {
                Ok(contents) => {
                    let trimmed = contents.trim();

                    if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed.to_string())
                    }
                }

                Err(e) => {
                    warn!("Failed to read {file_var} from {path}: {e}");
                    None
                }
            };
        }
    }

    if let Ok(value) = std::env::var(name) {
        let trimmed = value.trim();

        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    None
}

pub fn require_secret(key: EnvVar) -> Result<String> {
    get_secret(key).ok_or_else(|| Error::Config(format!("{} is not set", key.as_str())))
}

pub fn get_secret_or(key: EnvVar, default: &str) -> String {
    get_secret(key).unwrap_or_else(|| default.to_string())
}

pub fn get_secret_parsed<T>(key: EnvVar, default: T) -> Result<T>
where
    T: FromStr,
    T::Err: Display,
{
    match get_secret(key) {
        Some(value) => value
            .parse::<T>()
            .map_err(|e| Error::Config(format!("Invalid {}: {e}", key.as_str()))),
        None => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};
    use tempfile::tempdir;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    struct EnvGuard {
        _lock: MutexGuard<'static, ()>,
        key: &'static str,
        file_key: String,
    }

    impl EnvGuard {
        fn new(secret: EnvVar) -> Self {
            let lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let key = secret.as_str();
            let file_key = format!("{key}_FILE");
            std::env::remove_var(key);
            std::env::remove_var(&file_key);
            Self {
                _lock: lock,
                key,
                file_key,
            }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            std::env::remove_var(self.key);
            std::env::remove_var(&self.file_key);
        }
    }

    #[test]
    fn test_get_secret_missing() {
        let _guard = EnvGuard::new(EnvVar::TursoUrl);
        assert_eq!(get_secret(EnvVar::TursoUrl), None);
    }

    #[test]
    fn test_get_secret_from_env_trimmed() {
        let _guard = EnvGuard::new(EnvVar::TursoUrl);
        std::env::set_var("TURSO_URL", "  libsql://example.turso.io \n ");
        assert_eq!(
            get_secret(EnvVar::TursoUrl),
            Some("libsql://example.turso.io".to_string())
        );
    }

    #[test]
    fn test_get_secret_empty_env_returns_none() {
        let _guard = EnvGuard::new(EnvVar::TursoUrl);
        std::env::set_var("TURSO_URL", "   \n\t ");
        assert_eq!(get_secret(EnvVar::TursoUrl), None);
    }

    #[test]
    fn test_get_secret_from_file_overrides_env() {
        let _guard = EnvGuard::new(EnvVar::TursoToken);
        let dir = tempdir().unwrap();
        let path = dir.path().join("turso_token");
        fs::write(&path, "  file-token \n\n").unwrap();

        std::env::set_var("TURSO_TOKEN", "env-token");
        std::env::set_var("TURSO_TOKEN_FILE", path.to_str().unwrap());

        assert_eq!(
            get_secret(EnvVar::TursoToken),
            Some("file-token".to_string())
        );
    }

    #[test]
    fn test_get_secret_empty_file_returns_none() {
        let _guard = EnvGuard::new(EnvVar::TursoToken);
        let dir = tempdir().unwrap();
        let path = dir.path().join("empty_token");
        fs::write(&path, "  \n ").unwrap();

        std::env::set_var("TURSO_TOKEN", "env-token");
        std::env::set_var("TURSO_TOKEN_FILE", path.to_str().unwrap());

        assert_eq!(get_secret(EnvVar::TursoToken), None);
    }

    #[test]
    fn test_get_secret_unreadable_file_returns_none() {
        let _guard = EnvGuard::new(EnvVar::TursoToken);
        std::env::set_var("TURSO_TOKEN", "env-token");
        std::env::set_var("TURSO_TOKEN_FILE", "/nonexistent/path/to/secret");

        assert_eq!(get_secret(EnvVar::TursoToken), None);
    }

    #[test]
    fn test_get_secret_empty_file_var_falls_back_to_env() {
        let _guard = EnvGuard::new(EnvVar::TursoToken);
        std::env::set_var("TURSO_TOKEN_FILE", "   ");
        std::env::set_var("TURSO_TOKEN", "env-token");

        assert_eq!(
            get_secret(EnvVar::TursoToken),
            Some("env-token".to_string())
        );
    }

    #[test]
    fn test_require_secret_error_names_key() {
        let _guard = EnvGuard::new(EnvVar::SqsUrl);
        let err = require_secret(EnvVar::SqsUrl).unwrap_err();
        assert_eq!(err.to_string(), "Config error: SQS_URL is not set");
    }
}
