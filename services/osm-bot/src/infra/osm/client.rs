//! OpenStreetMap API client.
//!
//! Ported from the application's `infra/osm/client.rs`. Authentication, the
//! changeset tags, and the node bodies are identical; the bot adds a changeset
//! download used by crash recovery.

use super::schemas::format_new_tree_node;
use super::schemas::format_node_update;
use super::schemas::parse_osm_xml;
use super::schemas::OsmChangeset;
use super::schemas::OsmElement;
use super::schemas::CHANGESET_HOST;
use super::schemas::CHANGESET_SOURCE;
use anyhow::bail;
use anyhow::Context;
use log::debug;
use log::info;
use log::warn;
use reqwest::Method;
use reqwest::StatusCode;
use serde_json::Value;

#[derive(Clone)]
pub struct OsmClient {
    client: reqwest::Client,
    api_url: String,
    token: String,
    hashtag: Option<String>,
    activity: Option<String>,
    user_agent: String,
}

impl OsmClient {
    pub fn new(
        api_url: &str,
        token: &str,
        hashtag: Option<String>,
        activity: Option<String>,
        contact: &str,
    ) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_url: api_url.trim_end_matches('/').to_string(),
            token: token.to_string(),
            hashtag,
            activity,
            user_agent: format!("osm-bot/{} ({contact})", env!("CARGO_PKG_VERSION")),
        }
    }

    pub async fn create_changeset(&self, comment: &str) -> anyhow::Result<u64> {
        let changeset = OsmChangeset {
            created_by: format!("osm-bot/{}", env!("CARGO_PKG_VERSION")),
            host: CHANGESET_HOST.to_string(),
            bot: true,
            source: CHANGESET_SOURCE.to_string(),
            comment: self.format_changeset_comment(comment),
        };

        let body = format!("<osm>{changeset}</osm>");
        let url = format!("{}/changeset/create", self.api_url);
        let (status, text) = self.send(Method::PUT, &url, &body).await?;

        if !status.is_success() {
            bail!("OSM changeset creation failed with status {status}: {text}");
        }

        let id = text
            .trim()
            .parse::<u64>()
            .with_context(|| format!("Cannot parse the OSM changeset id: {text:?}"))?;

        info!("Created OSM changeset {id}");

        Ok(id)
    }

    pub async fn close_changeset(&self, id: u64) -> anyhow::Result<()> {
        let url = format!("{}/changeset/{id}/close", self.api_url);
        let (status, text) = self.send(Method::PUT, &url, "").await?;

        if status == StatusCode::CONFLICT {
            warn!("OSM changeset {id} was already closed.");

            return Ok(());
        }

        if !status.is_success() {
            bail!("Closing the OSM changeset {id} failed with status {status}: {text}");
        }

        info!("Closed OSM changeset {id}");

        Ok(())
    }

    pub async fn create_node(
        &self,
        changeset_id: u64,
        tree_id: u64,
        tree: &crate::domain::OsmTreeRecord,
    ) -> anyhow::Result<u64> {
        let url = format!("{}/node/create", self.api_url);
        let body = format!(
            "<osm>{}</osm>",
            format_new_tree_node(changeset_id, tree_id, tree)
        );
        let (status, text) = self.send(Method::PUT, &url, &body).await?;

        if !status.is_success() {
            bail!("Creating an OSM node failed with status {status}: {text}");
        }

        let id = text
            .trim()
            .parse::<u64>()
            .with_context(|| format!("Cannot parse the OSM node id: {text:?}"))?;

        info!("Created OSM node {id} for tree {tree_id}");

        Ok(id)
    }

    /// Returns the new node version, or `None` when OSM reports the node as
    /// already deleted (HTTP 410).
    pub async fn update_node(
        &self,
        changeset_id: u64,
        element: &OsmElement,
    ) -> anyhow::Result<Option<u64>> {
        let url = format!("{}/node/{}", self.api_url, element.id);
        let body = format!("<osm>{}</osm>", format_node_update(changeset_id, element));
        let (status, text) = self.send(Method::PUT, &url, &body).await?;

        if status == StatusCode::GONE {
            warn!("OSM node {} is already deleted.", element.id);

            return Ok(None);
        }

        if !status.is_success() {
            bail!(
                "Updating the OSM node {} failed with status {status}: {text}",
                element.id
            );
        }

        info!("OSM node {} updated.", element.id);

        Ok(text.trim().parse::<u64>().ok())
    }

    pub async fn upload_diff(&self, changeset_id: u64, xml: &str) -> anyhow::Result<()> {
        let url = format!("{}/changeset/{changeset_id}/upload", self.api_url);
        let (status, text) = self.send(Method::POST, &url, xml).await?;

        if status == StatusCode::GONE {
            warn!("The OSM diff target is already deleted.");

            return Ok(());
        }

        if !status.is_success() {
            bail!("Uploading the OSM diff to changeset {changeset_id} failed: {status}: {text}");
        }

        info!("Uploaded an OSM diff to changeset {changeset_id}");

        Ok(())
    }

    /// Returns `None` when the node does not exist or is deleted.
    pub async fn get_node(&self, id: u64) -> anyhow::Result<Option<OsmElement>> {
        let url = format!("{}/node/{id}.json", self.api_url);
        let (status, text) = self.get(&url).await?;

        if status == StatusCode::NOT_FOUND || status == StatusCode::GONE {
            debug!("OSM node {id} does not exist.");

            return Ok(None);
        }

        if !status.is_success() {
            bail!("Reading the OSM node {id} failed with status {status}: {text}");
        }

        let json: Value =
            serde_json::from_str(&text).context("Cannot parse the OSM node response")?;

        let elements = match json["elements"].as_array() {
            Some(elements) => elements,
            None => bail!("The OSM node response has no elements array"),
        };

        let element = match elements.first() {
            Some(element) => element,
            None => return Ok(None),
        };

        let element = serde_json::from_value(element.clone())
            .with_context(|| format!("Cannot parse the OSM node {id}"))?;

        Ok(Some(element))
    }

    pub async fn download_changeset(&self, id: u64) -> anyhow::Result<Vec<OsmElement>> {
        let url = format!("{}/changeset/{id}/download", self.api_url);
        let (status, text) = self.get(&url).await?;

        if !status.is_success() {
            bail!("Downloading the OSM changeset {id} failed with status {status}: {text}");
        }

        parse_osm_xml(&text)
    }

    fn format_changeset_comment(&self, comment: &str) -> String {
        let mut comment = comment.to_string();

        if let Some(hashtag) = &self.hashtag {
            comment.push_str(&format!("\n\n #{hashtag}"));
        }

        if let Some(activity) = &self.activity {
            comment.push_str(&format!("\n\n{activity}"));
        }

        comment
    }

    async fn get(&self, url: &str) -> anyhow::Result<(StatusCode, String)> {
        let response = self
            .client
            .get(url)
            .bearer_auth(&self.token)
            .header("User-Agent", &self.user_agent)
            .send()
            .await
            .with_context(|| format!("Cannot query the OSM API: {url}"))?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();

        Ok((status, text))
    }

    async fn send(
        &self,
        method: Method,
        url: &str,
        body: &str,
    ) -> anyhow::Result<(StatusCode, String)> {
        debug!("OSM {method}: {url}; body: {body}");

        let response = self
            .client
            .request(method, url)
            .bearer_auth(&self.token)
            .header("User-Agent", &self.user_agent)
            .header("Content-Type", "text/xml")
            .body(body.to_string())
            .send()
            .await
            .with_context(|| format!("Cannot query the OSM API: {url}"))?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();

        Ok((status, text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client() -> OsmClient {
        OsmClient::new(
            "https://api.openstreetmap.org/api/0.6",
            "token",
            Some("treemapye".to_string()),
            Some("Trees of Yerevan survey.".to_string()),
            "https://yerevan.treemaps.app/",
        )
    }

    #[test]
    fn appends_hashtag_and_activity() {
        assert_eq!(
            client().format_changeset_comment("Update."),
            "Update.\n\n #treemapye\n\nTrees of Yerevan survey."
        );
    }

    #[test]
    fn has_no_comment_decoration_without_configuration() {
        let client = OsmClient::new("https://example.test", "token", None, None, "contact");

        assert_eq!(client.format_changeset_comment("Update."), "Update.");
    }
}
