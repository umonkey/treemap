//! Client for the application's public API, authenticated with the bot's
//! service token.

use super::schemas::AddTreePayload;
use super::schemas::JournalList;
use super::schemas::MeResponse;
use super::schemas::SetStatePayload;
use super::schemas::SetTagPayload;
use super::schemas::TagValueList;
use super::schemas::TreeIdList;
use super::schemas::TreeList;
use super::schemas::TreeRecord;
use super::schemas::UpdateTreePayload;
use anyhow::Context;
use reqwest::RequestBuilder;
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde_json::Value;

const TAG_PAGE_SIZE: &str = "1000";

#[derive(Clone)]
pub struct AppClient {
    client: reqwest::Client,
    base_url: String,
    token: String,
}

impl AppClient {
    pub fn new(base_url: &str, token: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
            token: token.to_string(),
        }
    }

    pub async fn list_journal(&self, cursor: &str, limit: u64) -> anyhow::Result<JournalList> {
        let request = self.client.get(self.url("/api/journal")).query(&[
            ("kind", "tree".to_string()),
            ("cursor", cursor.to_string()),
            ("limit", limit.to_string()),
        ]);

        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    pub async fn list_tag_values(
        &self,
        key: &str,
        cursor: Option<&str>,
    ) -> anyhow::Result<TagValueList> {
        let request = self
            .client
            .get(self.url(&format!("/api/trees/tags/{}", encode_segment(key))))
            .query(&pagination_query(cursor));

        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    pub async fn list_untagged(
        &self,
        key: &str,
        cursor: Option<&str>,
    ) -> anyhow::Result<TreeIdList> {
        let request = self
            .client
            .get(self.url(&format!("/api/trees/without-tag/{}", encode_segment(key))))
            .query(&pagination_query(cursor));

        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    /// Returns `None` when the tree has been deleted.
    pub async fn get_tree(&self, id: u64) -> anyhow::Result<Option<TreeRecord>> {
        let request = self.client.get(self.url(&format!("/api/trees/{id}")));
        let (status, body) = self.send(request).await?;

        if status == StatusCode::NOT_FOUND {
            return Ok(None);
        }

        Self::decode(status, body).map(Some)
    }

    pub async fn create_tree(&self, payload: &AddTreePayload) -> anyhow::Result<TreeList> {
        let request = self.client.post(self.url("/api/trees")).json(payload);

        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    pub async fn update_tree(
        &self,
        id: u64,
        payload: &UpdateTreePayload,
    ) -> anyhow::Result<TreeRecord> {
        let request = self
            .client
            .put(self.url(&format!("/api/trees/{id}")))
            .json(payload);

        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    pub async fn set_tag(&self, tree_id: u64, key: &str, value: &str) -> anyhow::Result<()> {
        let request = self
            .client
            .put(self.url(&format!(
                "/api/trees/{tree_id}/tags/{}",
                encode_segment(key)
            )))
            .json(&SetTagPayload { value });

        let (status, body) = self.send(request).await?;

        Self::decode::<Value>(status, body)?;

        Ok(())
    }

    /// Deletes a tag. A `404 Not Found` is treated as success so a retry after a
    /// partial merge repair is idempotent.
    pub async fn delete_tag(&self, tree_id: u64, key: &str) -> anyhow::Result<()> {
        let request = self.client.delete(self.url(&format!(
            "/api/trees/{tree_id}/tags/{}",
            encode_segment(key)
        )));

        let (status, body) = self.send(request).await?;

        if !status.is_success() && status != StatusCode::NOT_FOUND {
            anyhow::bail!("The app API returned status {status}: {body}");
        }

        Ok(())
    }

    pub async fn set_state(&self, tree_id: u64, state: &str) -> anyhow::Result<TreeRecord> {
        let request = self
            .client
            .put(self.url(&format!("/api/trees/{tree_id}/state")))
            .json(&SetStatePayload { value: state });

        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    pub async fn get_me(&self) -> anyhow::Result<MeResponse> {
        let request = self.client.get(self.url("/api/me"));
        let (status, body) = self.send(request).await?;

        Self::decode(status, body)
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn send(&self, request: RequestBuilder) -> anyhow::Result<(StatusCode, String)> {
        let response = request
            .bearer_auth(&self.token)
            .send()
            .await
            .context("The app API request failed")?;
        let status = response.status();
        let body = response.text().await.unwrap_or_default();

        Ok((status, body))
    }

    fn decode<T: DeserializeOwned>(status: StatusCode, body: String) -> anyhow::Result<T> {
        if !status.is_success() {
            anyhow::bail!("The app API returned status {status}: {body}");
        }

        serde_json::from_str(&body)
            .with_context(|| format!("Cannot parse the app response: {body}"))
    }
}

fn pagination_query(cursor: Option<&str>) -> Vec<(&'static str, String)> {
    let mut query = vec![("limit", TAG_PAGE_SIZE.to_string())];

    if let Some(value) = cursor {
        query.push(("cursor", value.to_string()));
    }

    query
}

/// Percent-encodes a single path segment. Tag keys contain a colon, which is
/// legal in a path but simpler to encode.
pub fn encode_segment(value: &str) -> String {
    let mut result = String::with_capacity(value.len());

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(byte as char)
            }
            other => result.push_str(&format!("%{other:02X}")),
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_tag_keys_for_the_path() {
        assert_eq!(encode_segment("osm:id"), "osm%3Aid");
        assert_eq!(encode_segment("simple-key_1.0~"), "simple-key_1.0~");
    }

    #[test]
    fn builds_urls_without_a_double_slash() {
        let client = AppClient::new("http://backend:8080/", "token");

        assert_eq!(client.url("/api/me"), "http://backend:8080/api/me");
    }

    #[test]
    fn non_success_statuses_become_errors_with_the_body() {
        let error = AppClient::decode::<Value>(
            StatusCode::BAD_REQUEST,
            r#"{"error":{"code":"BadRequest"}}"#.to_string(),
        )
        .expect_err("A non-success status must fail.");

        assert!(error.to_string().contains("400"));
        assert!(error.to_string().contains("BadRequest"));
    }

    #[test]
    fn decodes_json_on_success() {
        let value: Value = AppClient::decode(StatusCode::OK, r#"{"ok":true}"#.to_string())
            .expect("Decoding failed.");

        assert_eq!(value["ok"], true);
    }

    #[test]
    fn builds_pagination_query_with_and_without_cursor() {
        assert_eq!(
            pagination_query(None),
            vec![("limit", TAG_PAGE_SIZE.to_string())]
        );
        assert_eq!(
            pagination_query(Some("42")),
            vec![
                ("limit", TAG_PAGE_SIZE.to_string()),
                ("cursor", "42".to_string()),
            ]
        );
    }
}
