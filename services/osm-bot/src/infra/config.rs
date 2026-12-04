//! Service configuration loaded from a YAML file.
//!
//! The file itself is required: a missing or unreadable file is a startup
//! error, never a silent fallback to defaults. Only the optional keys fall
//! back to the values below.

use anyhow::{bail, Context};
use serde::Deserialize;

const DEFAULT_CONFIG_PATH: &str = "osm-bot.yaml";

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub api_url: String,

    /// `[west, south, east, north]` in degrees.
    pub bbox: [f64; 4],

    pub overpass_endpoint: String,

    #[serde(default = "default_changeset_size")]
    pub changeset_size: usize,

    #[serde(default = "default_min_age")]
    pub min_age: u64,

    #[serde(default = "default_poll_interval")]
    pub poll_interval: u64,

    #[serde(default = "default_database")]
    pub database: String,

    #[serde(default = "default_secrets_path")]
    pub secrets_path: String,

    pub contact: String,

    #[serde(default)]
    pub hashtag: Option<String>,

    #[serde(default)]
    pub activity: Option<String>,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let path =
            std::env::var("OSM_BOT_CONFIG").unwrap_or_else(|_| DEFAULT_CONFIG_PATH.to_string());

        Self::from_path(&path)
    }

    pub fn from_path(path: &str) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("Cannot read the OSM bot config file: {path}"))?;

        Self::from_yaml(&text).with_context(|| format!("Invalid OSM bot config file: {path}"))
    }

    pub fn from_yaml(text: &str) -> anyhow::Result<Self> {
        let config: Self = serde_yaml_ng::from_str(text).context("Cannot parse the config YAML")?;

        config.validate()?;

        Ok(config)
    }

    fn validate(&self) -> anyhow::Result<()> {
        if self.api_url.trim().is_empty() {
            bail!("api_url must not be empty");
        }

        if self.overpass_endpoint.trim().is_empty() {
            bail!("overpass_endpoint must not be empty");
        }

        if self.contact.trim().is_empty() {
            bail!("contact must not be empty");
        }

        if self.changeset_size == 0 {
            bail!("changeset_size must be positive");
        }

        if self.poll_interval == 0 {
            bail!("poll_interval must be positive");
        }

        self.validate_bbox()
    }

    fn validate_bbox(&self) -> anyhow::Result<()> {
        let [west, south, east, north] = self.bbox;

        if !self.bbox.iter().all(|value| value.is_finite()) {
            bail!("bbox must contain four finite numbers");
        }

        if !(-180.0..=180.0).contains(&west) || !(-180.0..=180.0).contains(&east) {
            bail!("bbox longitudes must be between -180 and 180");
        }

        if !(-90.0..=90.0).contains(&south) || !(-90.0..=90.0).contains(&north) {
            bail!("bbox latitudes must be between -90 and 90");
        }

        if west >= east {
            bail!("bbox west must be smaller than east");
        }

        if south >= north {
            bail!("bbox south must be smaller than north");
        }

        Ok(())
    }
}

fn default_changeset_size() -> usize {
    100
}

fn default_min_age() -> u64 {
    3600
}

fn default_poll_interval() -> u64 {
    3600
}

fn default_database() -> String {
    "var/osm-bot.sqlite".to_string()
}

fn default_secrets_path() -> String {
    "/run/secrets".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"
api_url: http://backend:8080
bbox: [44.0, 40.0, 44.6, 40.3]
overpass_endpoint: https://overpass-api.de/api/interpreter
contact: https://yerevan.treemaps.app/
"#;

    #[test]
    fn parses_valid_config_and_applies_defaults() {
        let config = Config::from_yaml(VALID).expect("Config should parse.");

        assert_eq!(config.bbox, [44.0, 40.0, 44.6, 40.3]);
        assert_eq!(config.changeset_size, 100);
        assert_eq!(config.min_age, 3600);
        assert_eq!(config.poll_interval, 3600);
        assert_eq!(config.database, "var/osm-bot.sqlite");
        assert_eq!(config.secrets_path, "/run/secrets");
        assert_eq!(config.hashtag, None);
    }

    #[test]
    fn rejects_inverted_bbox() {
        let text = VALID.replace("[44.0, 40.0, 44.6, 40.3]", "[44.6, 40.0, 44.0, 40.3]");

        assert!(Config::from_yaml(&text).is_err());
    }

    #[test]
    fn rejects_bbox_outside_the_world() {
        let text = VALID.replace("[44.0, 40.0, 44.6, 40.3]", "[44.0, -100.0, 44.6, 40.3]");

        assert!(Config::from_yaml(&text).is_err());
    }

    #[test]
    fn rejects_zero_poll_interval_and_changeset_size() {
        let zero_poll = format!("{VALID}\npoll_interval: 0\n");
        let zero_size = format!("{VALID}\nchangeset_size: 0\n");

        assert!(Config::from_yaml(&zero_poll).is_err());
        assert!(Config::from_yaml(&zero_size).is_err());
    }

    #[test]
    fn rejects_missing_required_keys() {
        let missing_url = VALID.replace("api_url: http://backend:8080\n", "");

        assert!(Config::from_yaml(&missing_url).is_err());
    }

    #[test]
    fn missing_file_is_fatal() {
        assert!(Config::from_path("/nonexistent/osm-bot.yaml").is_err());
    }
}
