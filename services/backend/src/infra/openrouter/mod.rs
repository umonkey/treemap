//! OpenRouter vision API client for automated tree photo classification.

use crate::infra::secrets::{get_secret, get_secret_or, EnvVar};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use log::warn;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;
use tokio::sync::OnceCell;

const OPENROUTER_API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";
const OPENROUTER_TRANSCRIPTIONS_URL: &str = "https://openrouter.ai/api/v1/audio/transcriptions";
const OPENROUTER_MODELS_URL: &str = "https://openrouter.ai/api/v1/models";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const AUDIO_REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const CATALOG_TIMEOUT: Duration = Duration::from_secs(10);

const TRANSCRIPTION_KEYTERMS: &[&str] = &[
    "height",
    "girth",
    "circumference",
    "crown diameter",
    "bark damage",
    "v-fork",
    "cavity",
    "fungal bodies",
    "dry branches",
    "root damage",
    "open roots",
    "topping",
    "leaning",
    "species",
    "alive",
    "dead",
    "stump",
    "gone",
];

const OBSERVATION_FLAGS: &[&str] = &[
    "bark_damage",
    "dry_branches",
    "leaking",
    "root_damage",
    "open_roots",
    "topping",
    "fungal_bodies",
    "vfork",
    "cavities",
    "vines",
    "nests",
    "nesting_boxes",
    "bug_holes",
    "inclined",
];

const SYSTEM_PROMPT: &str = "\
You classify photos uploaded to a community tree-mapping platform.
Choose exactly one primary category:
- whole_tree: full tree or most of the crown and trunk visible
- bark: close-up of trunk bark or stem surface
- leaf: close-up of leaves, foliage, or needles
- flower: close-up of blossoms or inflorescences
- fruit: close-up of fruits, nuts, cones, or seeds
- tree_pit: soil, sidewalk cutout, grate, mulching, or root flare around the base
- damage: visible injury, disease, pests, fungal fruiting bodies, broken branches, or vandalism
- stump: cut or dead tree stump
- irrelevant: non-tree/non-plant subject (selfies, cars, buildings, screenshots) or unusable/blurry/dark photo
- other: valid tree-related photo that does not fit any named category above

Tie-breaking rules:
- If damage or disease is a prominent subject of the photo, prefer damage over other categories.
- Use irrelevant for photos that are not about trees/plants or are too blurry or dark to interpret.
- Use other only for valid tree-related photos that do not fit the named categories.

Also return:
- tags: short lowercase snake_case secondary tags for notable attributes (e.g. street_tree, young_tree, autumn_foliage, pruning, dry_soil).
- description: a concise 1-2 sentence description in English of what is visible in the photo.";

const INTERPRETATION_SYSTEM_PROMPT: &str = "\
You extract structured tree updates from a spoken field note.
The speaker may use English, Russian, or Armenian; understand all three.

Rules:
- Height and crown diameter are in meters; trunk circumference (girth) is in centimeters.
- Return null for any value that was not explicitly stated. Never guess or interpolate.
- Map a spoken species name to a Latin binomial.
- Only report defects that were explicitly mentioned, and use only the allowed flag names.
- Never infer destructive actions: do not delete, replace, or move the tree.
- Set state only when the speaker explicitly described the tree state.
- A comment is only the problem report the speaker actually stated; do not invent one.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageCategory {
    WholeTree,
    Bark,
    Leaf,
    Flower,
    Fruit,
    TreePit,
    Damage,
    Stump,
    Irrelevant,
    Other,
}

impl ImageCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WholeTree => "whole_tree",
            Self::Bark => "bark",
            Self::Leaf => "leaf",
            Self::Flower => "flower",
            Self::Fruit => "fruit",
            Self::TreePit => "tree_pit",
            Self::Damage => "damage",
            Self::Stump => "stump",
            Self::Irrelevant => "irrelevant",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageClassification {
    pub category: ImageCategory,
    pub tags: Vec<String>,
    pub description: String,
    pub model: String,
    pub cost: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transcription {
    pub text: String,
    pub model: String,
    pub cost: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct TranscriptionResponse {
    text: String,
    model: Option<String>,
    usage: Option<TranscriptionUsage>,
}

#[derive(Debug, Deserialize)]
struct TranscriptionUsage {
    cost: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct ModelCatalog {
    data: Vec<CatalogModel>,
}

#[derive(Debug, Deserialize)]
struct CatalogModel {
    id: String,
    #[serde(default)]
    reasoning: Option<CatalogReasoning>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct CatalogReasoning {
    #[serde(default)]
    mandatory: bool,
    #[serde(default)]
    supported_efforts: Option<Vec<String>>,
}

type ReasoningEfforts = HashMap<String, Option<String>>;

static REASONING_EFFORTS: OnceCell<ReasoningEfforts> = OnceCell::const_new();

/// `None` means "do not send a reasoning directive".
fn select_reasoning_effort(reasoning: Option<&CatalogReasoning>) -> Option<String> {
    let reasoning = reasoning?;

    let efforts = reasoning.supported_efforts.as_deref();
    let none_supported = efforts.is_none_or(|efforts| efforts.iter().any(|e| e == "none"));

    if !reasoning.mandatory && none_supported {
        return Some("none".to_string());
    }

    // `supported_efforts` is descending, so the last non-`none` entry is the cheapest effort.
    efforts.and_then(|efforts| {
        efforts
            .iter()
            .rev()
            .find(|effort| effort.as_str() != "none")
            .cloned()
    })
}

async fn fetch_reasoning_efforts(http: &reqwest::Client) -> Result<ReasoningEfforts> {
    let response = http
        .get(OPENROUTER_MODELS_URL)
        .timeout(CATALOG_TIMEOUT)
        .send()
        .await
        .map_err(|e| Error::Io(format!("OpenRouter model catalog request failed: {e}")))?;

    let status = response.status();

    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();

        return Err(Error::Io(format!(
            "OpenRouter model catalog returned HTTP {status}: {body}"
        )));
    }

    let catalog = response
        .json::<ModelCatalog>()
        .await
        .map_err(|e| Error::Io(format!("Failed to parse OpenRouter model catalog: {e}")))?;

    Ok(catalog
        .data
        .into_iter()
        .map(|model| (model.id, select_reasoning_effort(model.reasoning.as_ref())))
        .collect())
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ExtractedActions {
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub species: Option<String>,
    pub state: Option<String>,
    pub comment: Option<String>,
    #[serde(default)]
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct InterpretationContext {
    pub species: String,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: String,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Interpretation {
    pub actions: ExtractedActions,
    pub model: String,
    pub cost: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
    model: Option<String>,
    usage: Option<ChatUsage>,
}

#[derive(Debug, Deserialize)]
struct ChatUsage {
    cost: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawClassification {
    category: ImageCategory,
    tags: Vec<String>,
    description: String,
}

pub struct OpenRouterClient {
    http: reqwest::Client,
    api_key: Option<String>,
    model: String,
    transcription_model: String,
    interpretation_model: String,
}

impl OpenRouterClient {
    pub fn new(
        api_key: Option<String>,
        photo_model: String,
        transcription_model: String,
        interpretation_model: String,
    ) -> Self {
        let http = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        let api_key = api_key.and_then(|key| {
            let trimmed = key.trim();

            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        });

        Self {
            http,
            api_key,
            model: photo_model,
            transcription_model,
            interpretation_model,
        }
    }

    pub fn is_configured(&self) -> bool {
        self.api_key.is_some()
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    async fn reasoning_effort(&self, model: &str) -> Option<String> {
        match REASONING_EFFORTS
            .get_or_try_init(|| fetch_reasoning_efforts(&self.http))
            .await
        {
            Ok(efforts) => efforts.get(model).cloned().flatten(),
            Err(error) => {
                warn!(
                    "Could not load the OpenRouter model catalog; no reasoning directive will be sent: {error}"
                );

                None
            }
        }
    }

    pub async fn classify_image(&self, jpeg_bytes: &[u8]) -> Result<ImageClassification> {
        let api_key = self
            .api_key
            .as_deref()
            .ok_or_else(|| Error::Config("OPENROUTER_API_KEY is not configured".to_string()))?;

        let reasoning = self.reasoning_effort(&self.model).await;
        let payload = build_request_payload(&self.model, jpeg_bytes, reasoning.as_deref());

        let response = self
            .http
            .post(OPENROUTER_API_URL)
            .header(AUTHORIZATION, format!("Bearer {api_key}"))
            .header(CONTENT_TYPE, "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| Error::Io(format!("OpenRouter request failed: {e}")))?;

        let status = response.status();

        let body = response
            .text()
            .await
            .map_err(|e| Error::Io(format!("Failed to read OpenRouter response body: {e}")))?;

        if !status.is_success() {
            return Err(Error::Io(format!(
                "OpenRouter returned HTTP {status}: {body}"
            )));
        }

        parse_classification_response(&body, &self.model)
    }

    pub async fn transcribe_audio(
        &self,
        bytes: &[u8],
        format: &str,
        species: Option<&str>,
    ) -> Result<Transcription> {
        let api_key = self
            .api_key
            .as_deref()
            .ok_or_else(|| Error::Config("OPENROUTER_API_KEY is not configured".to_string()))?;

        let payload =
            build_transcription_payload(&self.transcription_model, bytes, format, species);

        let response = self
            .http
            .post(OPENROUTER_TRANSCRIPTIONS_URL)
            .header(AUTHORIZATION, format!("Bearer {api_key}"))
            .header(CONTENT_TYPE, "application/json")
            .timeout(AUDIO_REQUEST_TIMEOUT)
            .json(&payload)
            .send()
            .await
            .map_err(|e| Error::Io(format!("OpenRouter transcription request failed: {e}")))?;

        let status = response.status();

        let body = response.text().await.map_err(|e| {
            Error::Io(format!(
                "Failed to read OpenRouter transcription response body: {e}"
            ))
        })?;

        if !status.is_success() {
            return Err(Error::Io(format!(
                "OpenRouter transcription returned HTTP {status}: {body}"
            )));
        }

        parse_transcription_response(&body, &self.transcription_model)
    }

    pub async fn extract_actions(
        &self,
        transcript: &str,
        context: &InterpretationContext,
    ) -> Result<Interpretation> {
        let api_key = self
            .api_key
            .as_deref()
            .ok_or_else(|| Error::Config("OPENROUTER_API_KEY is not configured".to_string()))?;

        let reasoning = self.reasoning_effort(&self.interpretation_model).await;
        let payload = build_interpretation_payload(
            &self.interpretation_model,
            transcript,
            context,
            reasoning.as_deref(),
        );

        let response = self
            .http
            .post(OPENROUTER_API_URL)
            .header(AUTHORIZATION, format!("Bearer {api_key}"))
            .header(CONTENT_TYPE, "application/json")
            .json(&payload)
            .send()
            .await
            .map_err(|e| Error::Io(format!("OpenRouter interpretation request failed: {e}")))?;

        let status = response.status();

        let body = response.text().await.map_err(|e| {
            Error::Io(format!(
                "Failed to read OpenRouter interpretation response body: {e}"
            ))
        })?;

        if !status.is_success() {
            return Err(Error::Io(format!(
                "OpenRouter interpretation returned HTTP {status}: {body}"
            )));
        }

        parse_interpretation_response(&body, &self.interpretation_model)
    }
}

impl Injectable for OpenRouterClient {
    fn inject(_ctx: &dyn Context) -> Result<Self> {
        Ok(Self::new(
            get_secret(EnvVar::OpenrouterApiKey),
            get_secret_or(
                EnvVar::OpenrouterPhotoModel,
                "deepseek/deepseek-v4.1-flash-1017",
            ),
            get_secret_or(
                EnvVar::OpenrouterTranscriptionModel,
                "google/gemini-3.5-transcribe",
            ),
            get_secret_or(
                EnvVar::OpenrouterInterpretationModel,
                "google/gemini-3.5-flash",
            ),
        ))
    }
}

fn with_reasoning(mut payload: Value, effort: Option<&str>) -> Value {
    if let Some(effort) = effort {
        payload["reasoning"] = json!({ "effort": effort });
    }

    payload
}

fn build_request_payload(model: &str, jpeg_bytes: &[u8], reasoning: Option<&str>) -> Value {
    let encoded = encode_base64(jpeg_bytes);
    let data_url = format!("data:image/jpeg;base64,{encoded}");

    let payload = json!({
        "model": model,
        "messages": [
            {
                "role": "system",
                "content": SYSTEM_PROMPT
            },
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": "Classify this uploaded tree-mapping photo."
                    },
                    {
                        "type": "image_url",
                        "image_url": {
                            "url": data_url
                        }
                    }
                ]
            }
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": {
                "name": "image_classification",
                "strict": true,
                "schema": {
                    "type": "object",
                    "properties": {
                        "category": {
                            "type": "string",
                            "enum": [
                                "whole_tree",
                                "bark",
                                "leaf",
                                "flower",
                                "fruit",
                                "tree_pit",
                                "damage",
                                "stump",
                                "irrelevant",
                                "other"
                            ]
                        },
                        "tags": {
                            "type": "array",
                            "items": {
                                "type": "string"
                            }
                        },
                        "description": {
                            "type": "string"
                        }
                    },
                    "required": ["category", "tags", "description"],
                    "additionalProperties": false
                }
            }
        }
    });

    with_reasoning(payload, reasoning)
}

fn build_transcription_payload(
    model: &str,
    bytes: &[u8],
    format: &str,
    species: Option<&str>,
) -> Value {
    let mut keyterms: Vec<String> = TRANSCRIPTION_KEYTERMS
        .iter()
        .map(|term| (*term).to_string())
        .collect();

    if let Some(species) = species {
        let trimmed = species.trim();

        if !trimmed.is_empty() {
            keyterms.push(trimmed.to_string());
        }
    }

    json!({
        "model": model,
        "input_audio": {
            "data": encode_base64(bytes),
            "format": format
        },
        "keyterms": keyterms
    })
}

fn parse_transcription_response(body: &str, default_model: &str) -> Result<Transcription> {
    let response: TranscriptionResponse = serde_json::from_str(body).map_err(|e| {
        Error::Io(format!(
            "Failed to parse OpenRouter transcription response: {e}"
        ))
    })?;

    let model = response
        .model
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default_model.to_string());

    Ok(Transcription {
        text: response.text.trim().to_string(),
        model,
        cost: response.usage.and_then(|usage| usage.cost),
    })
}

fn build_interpretation_payload(
    model: &str,
    transcript: &str,
    context: &InterpretationContext,
    reasoning: Option<&str>,
) -> Value {
    let payload = json!({
        "model": model,
        "temperature": 0,
        "messages": [
            {
                "role": "system",
                "content": INTERPRETATION_SYSTEM_PROMPT
            },
            {
                "role": "user",
                "content": build_interpretation_context_text(transcript, context)
            }
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": {
                "name": "voice_actions",
                "strict": true,
                "schema": interpretation_schema()
            }
        }
    });

    with_reasoning(payload, reasoning)
}

fn interpretation_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "height": {
                "type": ["number", "null"]
            },
            "circumference": {
                "type": ["number", "null"]
            },
            "diameter": {
                "type": ["number", "null"]
            },
            "species": {
                "type": ["string", "null"]
            },
            "state": {
                "type": ["string", "null"],
                "enum": ["alive", "dead", "stump", "gone", "unknown", null]
            },
            "comment": {
                "type": ["string", "null"]
            },
            "flags": {
                "type": "array",
                "items": {
                    "type": "string",
                    "enum": OBSERVATION_FLAGS
                }
            }
        },
        "required": [
            "height",
            "circumference",
            "diameter",
            "species",
            "state",
            "comment",
            "flags"
        ],
        "additionalProperties": false
    })
}

fn build_interpretation_context_text(transcript: &str, context: &InterpretationContext) -> String {
    let flags = if context.flags.is_empty() {
        "none".to_string()
    } else {
        context.flags.join(", ")
    };

    format!(
        "Current tree:\n- species: {}\n- height (m): {}\n- circumference (cm): {}\n- crown diameter (m): {}\n- state: {}\n- observed flags: {}\n\nTranscript:\n{}",
        context.species,
        describe_optional(context.height),
        describe_optional(context.circumference),
        describe_optional(context.diameter),
        context.state,
        flags,
        transcript,
    )
}

fn describe_optional(value: Option<f64>) -> String {
    match value {
        Some(value) => value.to_string(),
        None => "unknown".to_string(),
    }
}

fn parse_interpretation_response(body: &str, default_model: &str) -> Result<Interpretation> {
    let completion: ChatCompletionResponse = serde_json::from_str(body).map_err(|e| {
        Error::Io(format!(
            "Failed to parse OpenRouter interpretation completion JSON: {e}"
        ))
    })?;

    let choice = completion
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| Error::Io("OpenRouter response contained no choices".to_string()))?;

    let raw_content = choice.message.content.ok_or_else(|| {
        Error::Io("OpenRouter interpretation choice had empty content".to_string())
    })?;

    let cleaned_content = strip_markdown_fence(&raw_content);

    let actions: ExtractedActions = serde_json::from_str(cleaned_content).map_err(|e| {
        Error::Io(format!(
            "Failed to parse OpenRouter interpretation payload: {e}"
        ))
    })?;

    let model = completion
        .model
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default_model.to_string());

    Ok(Interpretation {
        actions,
        model,
        cost: completion.usage.and_then(|usage| usage.cost),
    })
}

fn parse_classification_response(body: &str, default_model: &str) -> Result<ImageClassification> {
    let completion: ChatCompletionResponse = serde_json::from_str(body)
        .map_err(|e| Error::Io(format!("Failed to parse OpenRouter completion JSON: {e}")))?;

    let choice = completion
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| Error::Io("OpenRouter response contained no choices".to_string()))?;

    let raw_content = choice
        .message
        .content
        .ok_or_else(|| Error::Io("OpenRouter response choice had empty content".to_string()))?;

    let cleaned_content = strip_markdown_fence(&raw_content);

    let parsed: RawClassification = serde_json::from_str(cleaned_content).map_err(|e| {
        Error::Io(format!(
            "Failed to parse OpenRouter classification payload: {e}"
        ))
    })?;

    let tags = parsed
        .tags
        .into_iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    let model = completion
        .model
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| default_model.to_string());

    let cost = completion.usage.and_then(|u| u.cost);

    Ok(ImageClassification {
        category: parsed.category,
        tags,
        description: parsed.description.trim().to_string(),
        model,
        cost,
    })
}

fn strip_markdown_fence(content: &str) -> &str {
    let trimmed = content.trim();

    let Some(without_prefix) = trimmed.strip_prefix("```") else {
        return trimmed;
    };

    let after_lang = match without_prefix.find('\n') {
        Some(idx) => &without_prefix[idx + 1..],
        None => without_prefix,
    };

    after_lang.strip_suffix("```").unwrap_or(after_lang).trim()
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);

    for chunk in input.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(TABLE[(triple >> 18) & 0x3f] as char);
        out.push(TABLE[(triple >> 12) & 0x3f] as char);

        if chunk.len() > 1 {
            out.push(TABLE[(triple >> 6) & 0x3f] as char);
        } else {
            out.push('=');
        }

        if chunk.len() > 2 {
            out.push(TABLE[triple & 0x3f] as char);
        } else {
            out.push('=');
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_category_serialization() {
        let cases = [
            (ImageCategory::WholeTree, "whole_tree"),
            (ImageCategory::Bark, "bark"),
            (ImageCategory::Leaf, "leaf"),
            (ImageCategory::Flower, "flower"),
            (ImageCategory::Fruit, "fruit"),
            (ImageCategory::TreePit, "tree_pit"),
            (ImageCategory::Damage, "damage"),
            (ImageCategory::Stump, "stump"),
            (ImageCategory::Irrelevant, "irrelevant"),
            (ImageCategory::Other, "other"),
        ];

        for (variant, expected) in cases {
            assert_eq!(variant.as_str(), expected);

            let serialized = serde_json::to_string(&variant).unwrap();
            assert_eq!(serialized, format!("\"{expected}\""));

            let deserialized: ImageCategory = serde_json::from_str(&serialized).unwrap();
            assert_eq!(deserialized, variant);
        }
    }

    #[test]
    fn test_is_configured() {
        let unconfigured = OpenRouterClient::new(
            None,
            "deepseek/deepseek-v4.1-flash-1017".to_string(),
            "google/gemini-3.5-transcribe".to_string(),
            "google/gemini-2.5-flash".to_string(),
        );
        assert!(!unconfigured.is_configured());
        assert_eq!(unconfigured.model(), "deepseek/deepseek-v4.1-flash-1017");

        let blank = OpenRouterClient::new(
            Some("   ".to_string()),
            "deepseek/deepseek-v4.1-flash-1017".to_string(),
            "google/gemini-3.5-transcribe".to_string(),
            "google/gemini-2.5-flash".to_string(),
        );
        assert!(!blank.is_configured());

        let configured = OpenRouterClient::new(
            Some("sk-or-test".to_string()),
            "deepseek/deepseek-v4.1-flash-1017".to_string(),
            "google/gemini-3.5-transcribe".to_string(),
            "google/gemini-2.5-flash".to_string(),
        );
        assert!(configured.is_configured());
    }

    #[test]
    fn test_parse_structured_json_response() {
        let body = r#"{
            "model": "deepseek/deepseek-v4.1-flash-1017",
            "usage": {
                "cost": 0.000015
            },
            "choices": [
                {
                    "message": {
                        "content": "{\"category\":\"whole_tree\",\"tags\":[\"street_tree\",\"summer_foliage\",\"\"],\"description\":\"A mature deciduous tree growing along a city sidewalk.\"}"
                    }
                }
            ]
        }"#;

        let parsed =
            parse_classification_response(body, "deepseek/deepseek-v4.1-flash-1017").unwrap();

        assert_eq!(parsed.category, ImageCategory::WholeTree);
        assert_eq!(parsed.tags, vec!["street_tree", "summer_foliage"]);
        assert_eq!(
            parsed.description,
            "A mature deciduous tree growing along a city sidewalk."
        );
        assert_eq!(parsed.model, "deepseek/deepseek-v4.1-flash-1017");
        assert_eq!(parsed.cost, Some(0.000015));
    }

    #[test]
    fn test_parse_markdown_fenced_response() {
        let body = r#"{
            "choices": [
                {
                    "message": {
                        "content": "```json\n{\"category\":\"damage\",\"tags\":[\"bark_wound\"],\"description\":\"Deep vertical crack on the lower trunk.\"}\n```"
                    }
                }
            ]
        }"#;

        let parsed =
            parse_classification_response(body, "deepseek/deepseek-v4.1-flash-1017").unwrap();

        assert_eq!(parsed.category, ImageCategory::Damage);
        assert_eq!(parsed.tags, vec!["bark_wound"]);
        assert_eq!(
            parsed.description,
            "Deep vertical crack on the lower trunk."
        );
        assert_eq!(parsed.model, "deepseek/deepseek-v4.1-flash-1017");
        assert_eq!(parsed.cost, None);
    }

    #[test]
    fn test_build_request_payload_disables_reasoning_and_sets_schema() {
        let payload =
            build_request_payload("deepseek/deepseek-v4.1-flash-1017", b"abc", Some("none"));

        assert_eq!(payload["model"], "deepseek/deepseek-v4.1-flash-1017");
        assert_eq!(payload["reasoning"]["effort"], "none");
        assert_eq!(payload["response_format"]["type"], "json_schema");
        assert_eq!(
            payload["messages"][1]["content"][1]["image_url"]["url"],
            "data:image/jpeg;base64,YWJj"
        );
    }

    #[test]
    fn test_build_request_payload_sets_reasoning_effort() {
        let payload = build_request_payload("google/gemini-3.5-flash", b"abc", Some("minimal"));

        assert_eq!(payload["reasoning"]["effort"], "minimal");
    }

    #[test]
    fn test_build_request_payload_omits_reasoning_when_absent() {
        let payload = build_request_payload("google/gemini-3.5-flash", b"abc", None);

        assert!(payload.get("reasoning").is_none());
    }

    #[test]
    fn test_build_interpretation_payload_omits_reasoning_when_absent() {
        let context = InterpretationContext::default();

        let payload =
            build_interpretation_payload("google/gemini-3.5-flash", "text", &context, None);

        assert!(payload.get("reasoning").is_none());
    }

    #[test]
    fn test_encode_base64() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert_eq!(encode_base64(b"foo"), "Zm9v");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn test_build_transcription_payload_uses_input_audio_and_keyterms() {
        let payload = build_transcription_payload(
            "google/gemini-3.5-transcribe",
            b"abc",
            "webm",
            Some("Tilia cordata"),
        );

        assert_eq!(payload["model"], "google/gemini-3.5-transcribe");
        assert_eq!(payload["input_audio"]["data"], "YWJj");
        assert_eq!(payload["input_audio"]["format"], "webm");
        assert!(payload.get("prompt").is_none());

        let keyterms = payload["keyterms"]
            .as_array()
            .expect("keyterms must be an array");

        assert!(keyterms.iter().any(|term| term == "height"));
        assert!(keyterms.iter().any(|term| term == "Tilia cordata"));
        assert_eq!(keyterms.len(), TRANSCRIPTION_KEYTERMS.len() + 1);
    }

    #[test]
    fn test_build_transcription_payload_skips_blank_species() {
        let payload = build_transcription_payload(
            "google/gemini-3.5-transcribe",
            b"abc",
            "webm",
            Some("   "),
        );

        assert_eq!(
            payload["keyterms"].as_array().map(Vec::len),
            Some(TRANSCRIPTION_KEYTERMS.len())
        );
    }

    #[test]
    fn test_parse_transcription_response_with_cost() {
        let body = r#"{
            "text": "  Make the tree twelve meters tall.  ",
            "model": "google/gemini-3.5-transcribe",
            "usage": {
                "cost": 0.00042
            }
        }"#;

        let parsed = parse_transcription_response(body, "fallback/model").unwrap();

        assert_eq!(parsed.text, "Make the tree twelve meters tall.");
        assert_eq!(parsed.model, "google/gemini-3.5-transcribe");
        assert_eq!(parsed.cost, Some(0.00042));
    }

    #[test]
    fn test_parse_transcription_response_falls_back_to_default_model() {
        let body = r#"{
            "text": "The trunk has bark damage.",
            "usage": {}
        }"#;

        let parsed = parse_transcription_response(body, "google/gemini-3.5-transcribe").unwrap();

        assert_eq!(parsed.text, "The trunk has bark damage.");
        assert_eq!(parsed.model, "google/gemini-3.5-transcribe");
        assert_eq!(parsed.cost, None);
    }

    #[test]
    fn test_build_interpretation_payload_sets_strict_schema() {
        let context = InterpretationContext {
            species: "Tilia cordata".to_string(),
            height: Some(12.0),
            circumference: Some(95.0),
            diameter: Some(4.0),
            state: "alive".to_string(),
            flags: vec!["bark_damage".to_string()],
        };

        let payload = build_interpretation_payload(
            "google/gemini-3.5-flash",
            "It is about twelve meters tall.",
            &context,
            Some("none"),
        );

        assert_eq!(payload["model"], "google/gemini-3.5-flash");
        assert_eq!(payload["reasoning"]["effort"], "none");
        assert_eq!(payload["temperature"], 0);
        assert_eq!(payload["response_format"]["type"], "json_schema");
        assert_eq!(
            payload["response_format"]["json_schema"]["name"],
            "voice_actions"
        );
        assert_eq!(
            payload["response_format"]["json_schema"]["schema"]["additionalProperties"],
            false
        );

        let required = payload["response_format"]["json_schema"]["schema"]["required"]
            .as_array()
            .expect("required must be an array");

        for field in [
            "height",
            "circumference",
            "diameter",
            "species",
            "state",
            "comment",
            "flags",
        ] {
            assert!(required.iter().any(|item| item == field));
        }

        let user_content = payload["messages"][1]["content"]
            .as_str()
            .expect("user content must be a string");

        assert!(user_content.contains("Tilia cordata"));
        assert!(user_content.contains("It is about twelve meters tall."));
    }

    #[test]
    fn test_parse_interpretation_response_with_nulls_and_flags() {
        let body = r#"{
            "model": "google/gemini-2.5-flash",
            "usage": {
                "cost": 0.00001
            },
            "choices": [
                {
                    "message": {
                        "content": "```json\n{\"height\":12.5,\"circumference\":null,\"diameter\":null,\"species\":null,\"state\":null,\"comment\":\"Bark damage on the trunk\",\"flags\":[\"bark_damage\",\"cavities\"]}\n```"
                    }
                }
            ]
        }"#;

        let parsed = parse_interpretation_response(body, "fallback/model").unwrap();

        assert_eq!(parsed.actions.height, Some(12.5));
        assert_eq!(parsed.actions.circumference, None);
        assert_eq!(parsed.actions.species, None);
        assert_eq!(parsed.actions.state, None);
        assert_eq!(
            parsed.actions.comment.as_deref(),
            Some("Bark damage on the trunk")
        );
        assert_eq!(parsed.actions.flags, vec!["bark_damage", "cavities"]);
        assert_eq!(parsed.model, "google/gemini-2.5-flash");
        assert_eq!(parsed.cost, Some(0.00001));
    }

    #[test]
    fn test_parse_interpretation_response_missing_flags_defaults_to_empty() {
        let body = r#"{
            "choices": [
                {
                    "message": {
                        "content": "{\"height\":null,\"circumference\":null,\"diameter\":null,\"species\":\"Quercus robur\",\"state\":\"alive\",\"comment\":null}"
                    }
                }
            ]
        }"#;

        let parsed = parse_interpretation_response(body, "google/gemini-2.5-flash").unwrap();

        assert_eq!(parsed.actions.species.as_deref(), Some("Quercus robur"));
        assert_eq!(parsed.actions.state.as_deref(), Some("alive"));
        assert!(parsed.actions.flags.is_empty());
        assert_eq!(parsed.model, "google/gemini-2.5-flash");
        assert_eq!(parsed.cost, None);
    }

    fn reasoning(mandatory: bool, efforts: Option<&[&str]>) -> CatalogReasoning {
        CatalogReasoning {
            mandatory,
            supported_efforts: efforts
                .map(|efforts| efforts.iter().map(|effort| (*effort).to_string()).collect()),
        }
    }

    #[test]
    fn test_select_reasoning_effort_optional_disables_when_none_supported() {
        let reasoning = reasoning(false, Some(&["high", "medium", "low", "minimal", "none"]));

        assert_eq!(
            select_reasoning_effort(Some(&reasoning)),
            Some("none".to_string())
        );
    }

    #[test]
    fn test_select_reasoning_effort_optional_without_none_uses_lowest() {
        let reasoning = reasoning(false, Some(&["high", "medium", "low", "minimal"]));

        assert_eq!(
            select_reasoning_effort(Some(&reasoning)),
            Some("minimal".to_string())
        );
    }

    #[test]
    fn test_select_reasoning_effort_mandatory_uses_lowest_non_none() {
        let reasoning = reasoning(true, Some(&["high", "medium", "low", "minimal", "none"]));

        assert_eq!(
            select_reasoning_effort(Some(&reasoning)),
            Some("minimal".to_string())
        );
    }

    #[test]
    fn test_select_reasoning_effort_mandatory_without_efforts_is_none() {
        let reasoning = reasoning(true, None);

        assert_eq!(select_reasoning_effort(Some(&reasoning)), None);
    }

    #[test]
    fn test_select_reasoning_effort_without_metadata_is_none() {
        assert_eq!(select_reasoning_effort(None), None);
    }

    #[test]
    fn test_select_reasoning_effort_empty_efforts_is_none() {
        let reasoning = reasoning(false, Some(&[]));

        assert_eq!(select_reasoning_effort(Some(&reasoning)), None);
    }

    #[test]
    fn test_catalog_parse_maps_reasoning_efforts() {
        let body = r#"{
            "data": [
                {
                    "id": "google/gemini-3.5-flash",
                    "reasoning": {
                        "mandatory": true,
                        "supported_efforts": ["high", "medium", "low", "minimal", "none"]
                    }
                },
                {
                    "id": "deepseek/deepseek-v4.1-flash-1017",
                    "reasoning": {
                        "mandatory": false,
                        "supported_efforts": ["high", "medium", "low", "minimal", "none"]
                    }
                },
                {
                    "id": "some/plain-model",
                    "reasoning": null
                }
            ]
        }"#;

        let catalog: ModelCatalog = serde_json::from_str(body).unwrap();
        let efforts: ReasoningEfforts = catalog
            .data
            .into_iter()
            .map(|model| (model.id, select_reasoning_effort(model.reasoning.as_ref())))
            .collect();

        assert_eq!(
            efforts.get("google/gemini-3.5-flash"),
            Some(&Some("minimal".to_string()))
        );
        assert_eq!(
            efforts.get("deepseek/deepseek-v4.1-flash-1017"),
            Some(&Some("none".to_string()))
        );
        assert_eq!(efforts.get("some/plain-model"), Some(&None));
    }
}
