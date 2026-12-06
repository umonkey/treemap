//! On-demand access to configuration and secrets via `<KEY>_FILE` and `<KEY>` env vars.

use log::warn;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvVar {
    ChatbotToken,
    ChatbotDatabase,
    FilesRegion,
    FilesEndpoint,
    FilesBucket,
    FilesKey,
    FilesSecret,
    FilesBaseUrl,
    WebsiteUrl,
    ReportRecipients,
    ChatbotInstanceId,
}

impl EnvVar {
    pub const fn env_name(self) -> &'static str {
        match self {
            Self::ChatbotToken => "CHATBOT_TOKEN",
            Self::ChatbotDatabase => "CHATBOT_DATABASE",
            Self::FilesRegion => "FILES_REGION",
            Self::FilesEndpoint => "FILES_ENDPOINT",
            Self::FilesBucket => "FILES_BUCKET",
            Self::FilesKey => "FILES_KEY",
            Self::FilesSecret => "FILES_SECRET",
            Self::FilesBaseUrl => "FILES_BASE_URL",
            Self::WebsiteUrl => "WEBSITE_URL",
            Self::ReportRecipients => "REPORT_RECIPIENTS",
            Self::ChatbotInstanceId => "CHATBOT_INSTANCE_ID",
        }
    }
}

/// Reads `<KEY>_FILE` (trimming file contents) and falls back to `<KEY>` (trimmed).
/// Empty or whitespace-only values are treated as `None`.
pub fn get_secret(key: EnvVar) -> Option<String> {
    let name = key.env_name();
    let file_var = format!("{name}_FILE");

    if let Ok(path) = std::env::var(&file_var) {
        let path = path.trim();

        if !path.is_empty() {
            match fs::read_to_string(path) {
                Ok(contents) => {
                    let trimmed = contents.trim();

                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                }

                Err(e) => {
                    warn!("Failed to read {file_var} at '{path}': {e}");
                }
            }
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

/// Reads a required secret or configuration value, returning an error naming the missing key.
pub fn require_secret(key: EnvVar) -> anyhow::Result<String> {
    let name = key.env_name();

    get_secret(key).ok_or_else(|| anyhow::anyhow!("{name} (or {name}_FILE) must be set"))
}

/// Parses comma-separated `REPORT_RECIPIENTS` into a list of non-empty recipient strings.
pub fn get_report_recipients() -> Vec<String> {
    get_secret(EnvVar::ReportRecipients)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

/// Reads `CHATBOT_INSTANCE_ID` as a positive integer, defaulting to `1` if unset or invalid.
pub fn get_instance_id() -> i64 {
    get_secret(EnvVar::ChatbotInstanceId)
        .and_then(|s| s.parse::<i64>().ok())
        .filter(|&id| id > 0)
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    struct EnvGuard {
        keys: Vec<String>,
    }

    impl EnvGuard {
        fn new(keys: &[&str]) -> Self {
            for key in keys {
                std::env::remove_var(key);
            }

            Self {
                keys: keys.iter().map(|k| (*k).to_string()).collect(),
            }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            for key in &self.keys {
                std::env::remove_var(key);
            }
        }
    }

    #[test]
    fn test_get_secret_from_env_trimmed() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::new(&["CHATBOT_TOKEN", "CHATBOT_TOKEN_FILE"]);

        std::env::set_var("CHATBOT_TOKEN", "  my-bot-token \n");
        assert_eq!(
            get_secret(EnvVar::ChatbotToken),
            Some("my-bot-token".to_string())
        );
    }

    #[test]
    fn test_get_secret_file_precedence_and_trim() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::new(&["FILES_KEY", "FILES_KEY_FILE"]);

        let dir = std::env::temp_dir().join("chatbot_test_secrets_precedence");
        fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("files_key");
        fs::write(&file_path, "  file-key-value \n\n").unwrap();

        std::env::set_var("FILES_KEY", "env-key-value");
        std::env::set_var("FILES_KEY_FILE", file_path.to_str().unwrap());

        assert_eq!(
            get_secret(EnvVar::FilesKey),
            Some("file-key-value".to_string())
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_get_secret_empty_returns_none() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::new(&["WEBSITE_URL", "WEBSITE_URL_FILE"]);

        let dir = std::env::temp_dir().join("chatbot_test_secrets_empty");
        fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("website_url");
        fs::write(&file_path, "   \n  ").unwrap();

        std::env::set_var("WEBSITE_URL_FILE", file_path.to_str().unwrap());
        std::env::set_var("WEBSITE_URL", "   ");

        assert_eq!(get_secret(EnvVar::WebsiteUrl), None);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_require_secret_missing_names_key() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::new(&["FILES_BUCKET", "FILES_BUCKET_FILE"]);

        let err = require_secret(EnvVar::FilesBucket).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("FILES_BUCKET"), "unexpected error: {msg}");
    }

    #[test]
    fn test_require_secret_present() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::new(&["FILES_BUCKET", "FILES_BUCKET_FILE"]);

        std::env::set_var("FILES_BUCKET", "trees-bucket");
        assert_eq!(require_secret(EnvVar::FilesBucket).unwrap(), "trees-bucket");
    }

    #[test]
    fn test_get_report_recipients() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = EnvGuard::new(&["REPORT_RECIPIENTS", "REPORT_RECIPIENTS_FILE"]);

        assert!(get_report_recipients().is_empty());

        std::env::set_var("REPORT_RECIPIENTS", " 123 , , 456:789 , ");
        assert_eq!(
            get_report_recipients(),
            vec!["123".to_string(), "456:789".to_string()]
        );
    }
}
