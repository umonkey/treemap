//! Service secrets, read from the environment first and then from the secrets
//! directory mounted by compose.

use anyhow::bail;
use log::debug;
use std::fs;

pub struct Secrets {
    pub osm_token: String,
    pub app_api_key: String,
}

impl Secrets {
    /// Both secrets are required. The `status` command never calls this.
    pub fn load(directory: &str) -> anyhow::Result<Self> {
        Ok(Self {
            osm_token: Self::require(directory, "OSM_TOKEN")?,
            app_api_key: Self::require(directory, "APP_API_KEY")?,
        })
    }

    fn require(directory: &str, key: &str) -> anyhow::Result<String> {
        let value = Self::from_env(key)
            .or_else(|| Self::from_file(directory, key))
            .or_else(|| Self::from_file(directory, &key.to_lowercase()));

        match value {
            Some(value) => Ok(value),
            None => bail!("Secret {key} must be set in the environment or in {directory}"),
        }
    }

    fn from_env(key: &str) -> Option<String> {
        let value = std::env::var(key).ok()?;

        debug!("Secret {key} read from the environment.");

        Self::clean(value)
    }

    fn from_file(directory: &str, name: &str) -> Option<String> {
        let path = format!("{directory}/{name}");

        let value = fs::read_to_string(&path).ok()?;

        debug!("Secret {name} read from {path}.");

        Self::clean(value)
    }

    fn clean(value: String) -> Option<String> {
        let value = value.trim().to_string();

        if value.is_empty() {
            return None;
        }

        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn reads_lowercase_secret_file_and_trims() {
        let directory = std::env::temp_dir().join("osm_bot_test_secrets");
        std::fs::create_dir_all(&directory).expect("Cannot create the test directory.");
        let path = directory.join("test_secret_name");
        let mut file = fs::File::create(&path).expect("Cannot create the secret file.");
        file.write_all(b"  value \n").expect("Cannot write.");
        let directory = directory.to_str().expect("Invalid test path.");

        assert_eq!(
            Secrets::require(directory, "TEST_SECRET_NAME")
                .expect("The lowercase file should load."),
            "value"
        );

        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn missing_secret_is_an_error() {
        let directory = std::env::temp_dir().join("osm_bot_empty_secrets");
        std::fs::create_dir_all(&directory).expect("Cannot create the test directory.");
        let directory = directory.to_str().expect("Invalid test path.");

        assert!(
            Secrets::require(directory, "OSM_BOT_TEST_ABSENT_SECRET").is_err(),
            "A missing secret must fail."
        );

        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn empty_env_value_falls_through_to_the_file() {
        std::env::set_var("OSM_BOT_TEST_EMPTY_SECRET", "   ");
        let directory = std::env::temp_dir().join("osm_bot_trim_secrets");
        std::fs::create_dir_all(&directory).expect("Cannot create the test directory.");
        let path = directory.join("osm_bot_test_empty_secret");
        fs::write(&path, "from_file").expect("Cannot write the secret file.");
        let directory = directory.to_str().expect("Invalid test path.");

        let value = Secrets::require(directory, "OSM_BOT_TEST_EMPTY_SECRET")
            .expect("The file value should be used.");

        assert_eq!(value, "from_file");

        std::env::remove_var("OSM_BOT_TEST_EMPTY_SECRET");
        let _ = fs::remove_dir_all(directory);
    }
}
