//! Service configuration and secrets, read on demand from `<KEY>_FILE` or `<KEY>`.

use anyhow::bail;
use anyhow::Context;
use log::debug;
use std::fs;

const DEFAULT_CHANGESET_SIZE: usize = 100;
const DEFAULT_MIN_AGE: u64 = 3600;
const DEFAULT_POLL_INTERVAL: u64 = 3600;
const DEFAULT_DATABASE: &str = "var/osm-bot.sqlite";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Secret {
    ApiUrl,
    SourceRegion,
    SourceBbox,
    OverpassEndpoint,
    ChangesetSize,
    MinAge,
    PollInterval,
    Database,
    Contact,
    Hashtag,
    Activity,
    OsmToken,
    AppApiKey,
}

impl Secret {
    pub const fn env_name(self) -> &'static str {
        match self {
            Self::ApiUrl => "API_URL",
            Self::SourceRegion => "SOURCE_REGION",
            Self::SourceBbox => "SOURCE_BBOX",
            Self::OverpassEndpoint => "OVERPASS_ENDPOINT",
            Self::ChangesetSize => "CHANGESET_SIZE",
            Self::MinAge => "MIN_AGE",
            Self::PollInterval => "POLL_INTERVAL",
            Self::Database => "DATABASE",
            Self::Contact => "CONTACT",
            Self::Hashtag => "HASHTAG",
            Self::Activity => "ACTIVITY",
            Self::OsmToken => "OSM_TOKEN",
            Self::AppApiKey => "APP_API_KEY",
        }
    }
}

/// Reads a configuration value or secret from `<KEY>_FILE` first, then `<KEY>`.
/// Empty or whitespace-only values are treated as unset (`None`).
pub fn get_secret(key: Secret) -> Option<String> {
    let name = key.env_name();
    let file_var = format!("{name}_FILE");

    if let Some(path) = read_env(&file_var) {
        if let Ok(contents) = fs::read_to_string(&path) {
            if let Some(value) = clean(contents) {
                debug!("Secret {name} read from {path}.");

                return Some(value);
            }
        }
    }

    if let Some(value) = read_env(name) {
        debug!("Secret {name} read from the environment.");

        return Some(value);
    }

    None
}

/// Reads a required configuration value or secret, failing if unset or empty.
pub fn require_secret(key: Secret) -> anyhow::Result<String> {
    let name = key.env_name();

    match get_secret(key) {
        Some(value) => Ok(value),
        None => bail!("Missing required configuration or secret: {name} (or {name}_FILE)"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PullSource {
    Region(String),
    Bbox([f64; 4]),
}

pub fn get_pull_source() -> anyhow::Result<PullSource> {
    match (
        get_secret(Secret::SourceRegion),
        get_secret(Secret::SourceBbox),
    ) {
        (Some(_), Some(_)) => {
            bail!("SOURCE_REGION and SOURCE_BBOX are mutually exclusive; set only one")
        }
        (Some(region), None) => Ok(PullSource::Region(region)),
        (None, Some(raw_bbox)) => Ok(PullSource::Bbox(parse_bbox(&raw_bbox)?)),
        (None, None) => {
            bail!("Missing required pull source: set SOURCE_REGION or SOURCE_BBOX (or *_FILE)")
        }
    }
}

pub fn parse_bbox(raw: &str) -> anyhow::Result<[f64; 4]> {
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();

    if parts.len() != 4 {
        bail!("SOURCE_BBOX must contain four comma-separated numbers: west,south,east,north");
    }

    let mut values = [0.0_f64; 4];

    for (index, part) in parts.iter().enumerate() {
        values[index] = part
            .parse::<f64>()
            .with_context(|| format!("Invalid coordinate in SOURCE_BBOX: {part}"))?;
    }

    validate_bbox(values)?;

    Ok(values)
}

pub fn get_changeset_size() -> anyhow::Result<usize> {
    let value = parse_optional_u64(Secret::ChangesetSize, DEFAULT_CHANGESET_SIZE as u64)?;

    if value == 0 {
        bail!("CHANGESET_SIZE must be positive");
    }

    usize::try_from(value).context("CHANGESET_SIZE is out of range")
}

pub fn get_min_age() -> anyhow::Result<u64> {
    parse_optional_u64(Secret::MinAge, DEFAULT_MIN_AGE)
}

pub fn get_poll_interval() -> anyhow::Result<u64> {
    let value = parse_optional_u64(Secret::PollInterval, DEFAULT_POLL_INTERVAL)?;

    if value == 0 {
        bail!("POLL_INTERVAL must be positive");
    }

    Ok(value)
}

pub fn get_database() -> String {
    get_secret(Secret::Database).unwrap_or_else(|| DEFAULT_DATABASE.to_string())
}

fn parse_optional_u64(key: Secret, default: u64) -> anyhow::Result<u64> {
    let Some(raw) = get_secret(key) else {
        return Ok(default);
    };

    let name = key.env_name();

    raw.parse::<u64>()
        .with_context(|| format!("{name} must be a non-negative integer, got: {raw}"))
}

fn validate_bbox(bbox: [f64; 4]) -> anyhow::Result<()> {
    let [west, south, east, north] = bbox;

    if !bbox.iter().all(|value| value.is_finite()) {
        bail!("SOURCE_BBOX must contain four finite numbers");
    }

    if !(-180.0..=180.0).contains(&west) || !(-180.0..=180.0).contains(&east) {
        bail!("SOURCE_BBOX longitudes must be between -180 and 180");
    }

    if !(-90.0..=90.0).contains(&south) || !(-90.0..=90.0).contains(&north) {
        bail!("SOURCE_BBOX latitudes must be between -90 and 90");
    }

    if west >= east {
        bail!("SOURCE_BBOX west must be smaller than east");
    }

    if south >= north {
        bail!("SOURCE_BBOX south must be smaller than north");
    }

    Ok(())
}

fn read_env(name: &str) -> Option<String> {
    let value = std::env::var(name).ok()?;

    clean(value)
}

fn clean(value: String) -> Option<String> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return None;
    }

    Some(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn clear_env(key: Secret) {
        let name = key.env_name();
        std::env::remove_var(name);
        std::env::remove_var(format!("{name}_FILE"));
    }

    #[test]
    fn get_secret_prefers_file_over_env_and_trims() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::OsmToken);

        let dir = std::env::temp_dir().join("osm_bot_test_file_over_env");
        fs::create_dir_all(&dir).expect("Cannot create test dir");
        let path = dir.join("osm_token");
        fs::write(&path, "  file-token \n").expect("Cannot write test file");

        std::env::set_var("OSM_TOKEN_FILE", path.to_str().expect("Valid path"));
        std::env::set_var("OSM_TOKEN", "env-token");

        assert_eq!(get_secret(Secret::OsmToken).as_deref(), Some("file-token"));

        clear_env(Secret::OsmToken);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn get_secret_falls_back_from_empty_file_to_env() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::AppApiKey);

        let dir = std::env::temp_dir().join("osm_bot_test_empty_file");
        fs::create_dir_all(&dir).expect("Cannot create test dir");
        let path = dir.join("app_api_key");
        fs::write(&path, "   \n").expect("Cannot write test file");

        std::env::set_var("APP_API_KEY_FILE", path.to_str().expect("Valid path"));
        std::env::set_var("APP_API_KEY", "  env-key  ");

        assert_eq!(get_secret(Secret::AppApiKey).as_deref(), Some("env-key"));

        clear_env(Secret::AppApiKey);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn get_secret_treats_whitespace_env_as_none() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::Hashtag);

        std::env::set_var("HASHTAG", "   ");

        assert_eq!(get_secret(Secret::Hashtag), None);

        clear_env(Secret::Hashtag);
    }

    #[test]
    fn require_secret_fails_with_key_name_when_missing() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::ApiUrl);

        let err = require_secret(Secret::ApiUrl).expect_err("Missing key must fail");

        assert!(err.to_string().contains("API_URL"));
    }

    #[test]
    fn parses_valid_bbox() {
        let bbox = parse_bbox("44.35, 40.05, 44.65, 40.25").expect("Valid bbox");

        assert_eq!(bbox, [44.35, 40.05, 44.65, 40.25]);
    }

    #[test]
    fn rejects_invalid_bbox() {
        assert!(parse_bbox("44.0, 40.0, 44.6").is_err());
        assert!(parse_bbox("44.6, 40.0, 44.0, 40.3").is_err());
        assert!(parse_bbox("44.0, -100.0, 44.6, 40.3").is_err());
        assert!(parse_bbox("44.0, NaN, 44.6, 40.3").is_err());
        assert!(parse_bbox("44.0, abc, 44.6, 40.3").is_err());
    }

    #[test]
    fn get_pull_source_reads_region() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::SourceRegion);
        clear_env(Secret::SourceBbox);

        std::env::set_var("SOURCE_REGION", "Yerevan");

        assert_eq!(
            get_pull_source().expect("Valid region source"),
            PullSource::Region("Yerevan".to_string())
        );

        clear_env(Secret::SourceRegion);
    }

    #[test]
    fn get_pull_source_reads_bbox() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::SourceRegion);
        clear_env(Secret::SourceBbox);

        std::env::set_var("SOURCE_BBOX", "44.35, 40.05, 44.65, 40.25");

        assert_eq!(
            get_pull_source().expect("Valid bbox source"),
            PullSource::Bbox([44.35, 40.05, 44.65, 40.25])
        );

        clear_env(Secret::SourceBbox);
    }

    #[test]
    fn get_pull_source_rejects_both_or_neither() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::SourceRegion);
        clear_env(Secret::SourceBbox);

        assert!(get_pull_source().is_err());

        std::env::set_var("SOURCE_REGION", "Yerevan");
        std::env::set_var("SOURCE_BBOX", "44.35, 40.05, 44.65, 40.25");

        assert!(get_pull_source().is_err());

        clear_env(Secret::SourceRegion);
        clear_env(Secret::SourceBbox);
    }

    #[test]
    fn numeric_and_database_defaults_and_validation() {
        let _guard = ENV_LOCK.lock().expect("ENV_LOCK poisoned");
        clear_env(Secret::ChangesetSize);
        clear_env(Secret::MinAge);
        clear_env(Secret::PollInterval);
        clear_env(Secret::Database);

        assert_eq!(get_changeset_size().expect("default changeset size"), 100);
        assert_eq!(get_min_age().expect("default min age"), 3600);
        assert_eq!(get_poll_interval().expect("default poll interval"), 3600);
        assert_eq!(get_database(), "var/osm-bot.sqlite");

        std::env::set_var("CHANGESET_SIZE", "0");
        assert!(get_changeset_size().is_err());

        std::env::set_var("POLL_INTERVAL", "0");
        assert!(get_poll_interval().is_err());

        std::env::set_var("MIN_AGE", "0");
        assert_eq!(get_min_age().expect("zero min age is allowed"), 0);

        clear_env(Secret::ChangesetSize);
        clear_env(Secret::MinAge);
        clear_env(Secret::PollInterval);
    }
}
