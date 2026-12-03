//! Overpass client with the bounded retry used by the application.
//!
//! Ported from the application's `infra/overpass/client.rs`: same endpoint
//! parameter, same `Referer` header, and the same ten-attempt backoff.

use crate::domain::OsmTreeRecord;
use anyhow::bail;
use anyhow::Context;
use log::debug;
use log::error;
use log::warn;
use reqwest::header::HeaderMap;
use reqwest::header::HeaderValue;
use serde_json::Value;
use std::time::Duration;
use tokio::time::sleep;
use url::Url;

const MAX_ATTEMPTS: u32 = 10;
const RETRY_DELAY_SECONDS: u64 = 10;

#[derive(Clone)]
pub struct OverpassClient {
    client: reqwest::Client,
    endpoint: String,
    user_agent: String,
    referrer: String,
}

impl OverpassClient {
    pub fn new(endpoint: &str, contact: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            endpoint: endpoint.to_string(),
            user_agent: format!("osm-bot/{} ({contact})", env!("CARGO_PKG_VERSION")),
            referrer: contact.to_string(),
        }
    }

    pub async fn query(&self, query: &str) -> anyhow::Result<Vec<OsmTreeRecord>> {
        let url = self.query_url(query)?;
        let json = self.read_json(&url).await?;

        let elements = match json["elements"].as_array() {
            Some(elements) => elements,
            None => bail!("The Overpass response has no elements array"),
        };

        let mut trees = Vec::new();

        for element in elements {
            match OsmTreeRecord::from_overpass(element) {
                Some(tree) => trees.push(tree),
                None => error!("Cannot parse an Overpass node: {element:?}"),
            }
        }

        Ok(trees)
    }

    fn query_url(&self, query: &str) -> anyhow::Result<String> {
        let url = Url::parse_with_params(&self.endpoint, &[("data", query)])
            .context("Cannot build the Overpass query URL")?;

        Ok(url.to_string())
    }

    async fn read_json(&self, url: &str) -> anyhow::Result<Value> {
        let mut attempt = 0;

        loop {
            attempt += 1;
            debug!("Sending an Overpass query to {url} (attempt {attempt})");

            let response = match self.client.get(url).headers(self.headers()).send().await {
                Ok(response) => response,
                Err(error) => {
                    if attempt >= MAX_ATTEMPTS {
                        bail!("Cannot send the Overpass query: {error}");
                    }

                    warn!("Overpass request failed (attempt {attempt}): {error}. Retrying.");

                    sleep(retry_delay(attempt)).await;

                    continue;
                }
            };

            let status = response.status();

            if status.is_success() {
                return response
                    .json()
                    .await
                    .context("Cannot parse the Overpass response");
            }

            if status.is_server_error() {
                if attempt >= MAX_ATTEMPTS {
                    let body = response.text().await.unwrap_or_default();

                    debug!("Overpass error response: {body}");

                    bail!("The Overpass query failed with status {status}");
                }

                warn!("Overpass query failed with status {status} (attempt {attempt}). Retrying.");

                sleep(retry_delay(attempt)).await;

                continue;
            }

            let body = response.text().await.unwrap_or_default();

            debug!("Overpass error response: {body}");

            bail!("The Overpass query failed with status {status}");
        }
    }

    fn headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();

        headers.insert(
            "User-Agent",
            HeaderValue::from_str(&self.user_agent).unwrap_or(HeaderValue::from_static("osm-bot")),
        );
        headers.insert(
            "Referer",
            HeaderValue::from_str(&self.referrer).unwrap_or(HeaderValue::from_static(
                "https://github.com/umonkey/treemap",
            )),
        );

        headers
    }
}

fn retry_delay(attempt: u32) -> Duration {
    Duration::from_secs(RETRY_DELAY_SECONDS * u64::from(attempt))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_query_url_with_the_data_parameter() {
        let client = OverpassClient::new("https://overpass-api.de/api/interpreter", "contact");
        let url = client
            .query_url("[out:json];node[natural=tree](40,44,40.5,44.5);out meta;")
            .expect("Cannot build the URL.");

        assert!(url.starts_with("https://overpass-api.de/api/interpreter?data="));
        assert!(url.contains("%5Bout%3Ajson%5D"));
    }

    #[test]
    fn backoff_grows_with_each_attempt() {
        assert_eq!(retry_delay(1), Duration::from_secs(10));
        assert_eq!(retry_delay(3), Duration::from_secs(30));
    }
}
