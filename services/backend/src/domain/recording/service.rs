//! Voice recording transcription and interpretation.
//!
//! `prepare` performs the network calls and read-only lookups with the base
//! application state, so the SQLite write lock is not held across the
//! OpenRouter requests. `apply` runs on a short immediate transaction and
//! writes the recording row plus the tree, observation, and comment changes.

use super::{Recording, RecordingEntity, RecordingRepository};
use crate::domain::comment::{CommentEntity, CommentService};
use crate::domain::cost::{
    usd_to_micro_usd, CostRepository, COST_ENTITY_RECORDING, COST_REASON_TRANSCRIPTION,
    COST_REASON_VOICE_INTERPRETATION,
};
use crate::domain::iam::IamService;
use crate::domain::instance::repository::InstanceRepository;
use crate::domain::observation::{Observation, ObservationFlags, ObservationService};
use crate::domain::species::{Species, SpeciesService};
use crate::domain::tree::{TreeService, TreeState, UpdateTreeRequest};
use crate::domain::user::UserRepository;
use crate::infra::openrouter::{ExtractedActions, InterpretationContext, OpenRouterClient};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use crate::utils::{get_timestamp, get_unique_id};
use log::{debug, error, info, warn};
use serde::Serialize;
use std::sync::Arc;

const MIN_HEIGHT_METERS: f64 = 0.5;
const MAX_HEIGHT_METERS: f64 = 60.0;
const MIN_CIRCUMFERENCE_CM: f64 = 1.0;
const MAX_CIRCUMFERENCE_CM: f64 = 1000.0;
const MIN_DIAMETER_METERS: f64 = 0.5;
const MAX_DIAMETER_METERS: f64 = 50.0;

const COMMENT_CREATE_PERMISSION: &str = "comment:create";

const ALLOWED_STATES: &[&str] = &["alive", "dead", "stump", "gone", "unknown"];

/// A recording after the network calls, sanitization, and read-only lookups.
///
/// It is built by `prepare` and consumed by `apply` inside the short write
/// transaction.
#[derive(Debug)]
pub struct PreparedRecording {
    pub id: u64,
    pub instance_id: u64,
    pub user_id: u64,
    pub entity_type: RecordingEntity,
    pub entity_id: u64,
    pub added_at: u64,
    pub text: String,
    pub understood: bool,
    pub update: Option<UpdateTreeRequest>,
    pub observation_flags: Option<ObservationFlags>,
    pub comment: Option<String>,
    pub applied: Vec<String>,
    pub warnings: Vec<String>,
}

/// The structured response returned to the client.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TranscriptionResult {
    pub id: String,
    pub understood: bool,
    pub text: String,
    pub applied: Vec<String>,
    pub warnings: Vec<String>,
}

struct BuildPreparedInput {
    id: u64,
    instance_id: u64,
    user_id: u64,
    entity_type: RecordingEntity,
    entity_id: u64,
    added_at: u64,
    text: String,
    actions: ExtractedActions,
    can_comment: bool,
}

struct FailureContext<'a> {
    instance_id: u64,
    user_id: u64,
    entity_type: RecordingEntity,
    entity_id: u64,
    transcript: Option<&'a str>,
    reason: &'a str,
    level: sentry::Level,
}

pub struct RecordingService {
    recordings: Arc<RecordingRepository>,
    trees: Arc<TreeService>,
    observations: Arc<ObservationService>,
    comments: Arc<CommentService>,
    species: Arc<SpeciesService>,
    iam: Arc<IamService>,
    instances: Arc<InstanceRepository>,
    users: Arc<UserRepository>,
    costs: Arc<CostRepository>,
    openrouter: Arc<OpenRouterClient>,
}

impl RecordingService {
    /// Transcribe and interpret the recording without writing to the database.
    pub async fn prepare(
        &self,
        instance_id: u64,
        user_id: u64,
        entity_type: RecordingEntity,
        entity_id: u64,
        content_type: &str,
        bytes: &[u8],
    ) -> Result<PreparedRecording> {
        let format = audio_format(content_type)?;

        let id = get_unique_id()?;
        let added_at = get_timestamp();

        // The action already validated the tree, so a miss here is a race.
        let tree = self
            .trees
            .get_tree_for_instance(entity_id, instance_id)
            .await?;

        let transcription = match self
            .openrouter
            .transcribe_audio(bytes, &format, Some(&tree.species))
            .await
        {
            Ok(transcription) => transcription,
            Err(error) => {
                let reason = format!("Voice transcription failed: {error}");

                self.report_failure(FailureContext {
                    instance_id,
                    user_id,
                    entity_type,
                    entity_id,
                    transcript: None,
                    reason: &reason,
                    level: sentry::Level::Error,
                })
                .await;

                return Err(error);
            }
        };

        debug!(
            "Voice transcription for recording {} (tree {}): model={}, cost={:?}, text={:?}",
            id, entity_id, transcription.model, transcription.cost, transcription.text
        );

        self.record_cost(
            instance_id,
            id,
            transcription.cost,
            COST_REASON_TRANSCRIPTION,
        )
        .await;

        let text = transcription.text;

        if text.is_empty() {
            debug!("Voice recording {id} for tree {entity_id} produced an empty transcript");

            self.report_failure(FailureContext {
                instance_id,
                user_id,
                entity_type,
                entity_id,
                transcript: None,
                reason: "Voice recording produced an empty transcript",
                level: sentry::Level::Warning,
            })
            .await;

            return Ok(PreparedRecording {
                id,
                instance_id,
                user_id,
                entity_type,
                entity_id,
                added_at,
                text,
                understood: false,
                update: None,
                observation_flags: None,
                comment: None,
                applied: Vec::new(),
                warnings: Vec::new(),
            });
        }

        info!(
            "User {} sent voice on tree {} (instance {}): {}",
            user_id,
            entity_id,
            instance_id,
            log_text(&text)
        );

        let observation = self.observations.get(entity_id).await?;

        let context = InterpretationContext {
            species: tree.species.clone(),
            height: tree.height,
            circumference: tree.circumference.map(|value| value * 100.0),
            diameter: tree.diameter,
            state: tree.state.as_str().to_string(),
            flags: observation_flag_names(&observation),
        };

        let interpretation = match self.openrouter.extract_actions(&text, &context).await {
            Ok(interpretation) => interpretation,
            Err(error) => {
                let reason = format!("Voice interpretation failed: {error}");

                self.report_failure(FailureContext {
                    instance_id,
                    user_id,
                    entity_type,
                    entity_id,
                    transcript: Some(&text),
                    reason: &reason,
                    level: sentry::Level::Error,
                })
                .await;

                return Err(error);
            }
        };

        debug!(
            "Voice interpretation for recording {}: model={}, cost={:?}, actions={:?}",
            id, interpretation.model, interpretation.cost, interpretation.actions
        );

        self.record_cost(
            instance_id,
            id,
            interpretation.cost,
            COST_REASON_VOICE_INTERPRETATION,
        )
        .await;

        let can_comment = self.can_comment(user_id).await?;

        self.build_prepared(BuildPreparedInput {
            id,
            instance_id,
            user_id,
            entity_type,
            entity_id,
            added_at,
            text,
            actions: interpretation.actions,
            can_comment,
        })
        .await
    }

    /// Apply a prepared recording inside the caller's short transaction.
    pub async fn apply(&self, mut prepared: PreparedRecording) -> Result<TranscriptionResult> {
        match self.apply_inner(&mut prepared).await {
            Ok(()) => {
                debug!(
                    "Applied voice recording {} on tree {}: user={}, instance={}, applied={:?}, warnings={:?}",
                    prepared.id,
                    prepared.entity_id,
                    prepared.user_id,
                    prepared.instance_id,
                    prepared.applied,
                    prepared.warnings
                );

                Ok(TranscriptionResult {
                    id: prepared.id.to_string(),
                    understood: prepared.understood,
                    text: prepared.text,
                    applied: prepared.applied,
                    warnings: prepared.warnings,
                })
            }
            Err(error) => {
                let reason = format!("Failed to apply voice recording {}: {error}", prepared.id);

                self.report_failure(FailureContext {
                    instance_id: prepared.instance_id,
                    user_id: prepared.user_id,
                    entity_type: prepared.entity_type,
                    entity_id: prepared.entity_id,
                    transcript: Some(&prepared.text),
                    reason: &reason,
                    level: sentry::Level::Error,
                })
                .await;

                Err(error)
            }
        }
    }

    async fn apply_inner(&self, prepared: &mut PreparedRecording) -> Result<()> {
        let recording = Recording {
            id: prepared.id,
            instance_id: prepared.instance_id,
            user_id: prepared.user_id,
            entity_type: prepared.entity_type.as_str().to_string(),
            entity_id: prepared.entity_id,
            added_at: prepared.added_at,
            processed_at: Some(get_timestamp()),
            text: Some(prepared.text.clone()),
            file_path: None,
        };

        self.recordings.add(&recording).await?;

        if let Some(update) = prepared.update.take() {
            self.trees.update_tree(prepared.instance_id, update).await?;
        }

        if let Some(extra) = prepared.observation_flags.take() {
            let current = self.observations.get(prepared.entity_id).await?;
            let merged = merge_flags(&current, &extra);

            if has_flags(&merged) {
                self.observations
                    .add(prepared.entity_id, prepared.user_id, merged)
                    .await?;
            }
        }

        if let Some(comment) = prepared.comment.take() {
            self.comments
                .add_comment(
                    prepared.instance_id,
                    CommentEntity::Tree,
                    prepared.entity_id,
                    Some(prepared.user_id),
                    &comment,
                )
                .await?;
        }

        Ok(())
    }

    async fn build_prepared(&self, input: BuildPreparedInput) -> Result<PreparedRecording> {
        let BuildPreparedInput {
            id,
            instance_id,
            user_id,
            entity_type,
            entity_id,
            added_at,
            text,
            actions,
            can_comment,
        } = input;

        let mut warnings = Vec::new();
        let mut applied = Vec::new();

        let height = sanitize_range(
            actions.height,
            MIN_HEIGHT_METERS,
            MAX_HEIGHT_METERS,
            "height",
            "meters",
            &mut warnings,
        );
        let circumference = sanitize_range(
            actions.circumference,
            MIN_CIRCUMFERENCE_CM,
            MAX_CIRCUMFERENCE_CM,
            "circumference",
            "centimeters",
            &mut warnings,
        )
        // The tree service normalizes integer centimetres to metres. Keep the
        // extracted value an integer so a fractional centimetre does not slip
        // through that normalization as metres.
        .map(f64::round);
        let diameter = sanitize_range(
            actions.diameter,
            MIN_DIAMETER_METERS,
            MAX_DIAMETER_METERS,
            "crown diameter",
            "meters",
            &mut warnings,
        );
        let state = sanitize_state(actions.state.as_deref(), &mut warnings);

        let species_query = actions
            .species
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());

        let mut species = None;
        let mut species_fallback = None;

        if let Some(query) = species_query {
            let candidates = self.species.search(query).await?;

            match resolve_species(query, &candidates) {
                Some(name) => species = Some(name.to_string()),
                None => {
                    warnings.push(format!(
                        "Could not match species '{query}' to the catalogue."
                    ));
                    species_fallback = Some(format!("Possible species: {query}"));
                }
            }
        }

        let update = build_update_request(
            entity_id,
            user_id,
            species,
            height,
            circumference,
            diameter,
            state,
        );

        if update.height.is_some() {
            applied.push("height".to_string());
        }

        if update.circumference.is_some() {
            applied.push("circumference".to_string());
        }

        if update.diameter.is_some() {
            applied.push("diameter".to_string());
        }

        if update.species.is_some() {
            applied.push("species".to_string());
        }

        if update.state.is_some() {
            applied.push("state".to_string());
        }

        let flags = flags_from_names(&actions.flags);
        let observation_flags = if has_flags(&flags) {
            applied.push("observation".to_string());
            Some(flags)
        } else {
            None
        };

        let mut comment_parts = Vec::new();

        if let Some(comment) = actions
            .comment
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            comment_parts.push(comment.to_string());
        }

        if let Some(fallback) = species_fallback {
            comment_parts.push(fallback);
        }

        let comment = if comment_parts.is_empty() {
            None
        } else if can_comment {
            applied.push("comment".to_string());
            Some(comment_parts.join("\n"))
        } else {
            warnings.push(
                "You do not have permission to add comments, so the comment was not saved."
                    .to_string(),
            );
            None
        };

        let update = if is_empty_update(&update) {
            None
        } else {
            Some(update)
        };

        let understood = is_understood(&update, &observation_flags, &comment);

        if !understood {
            self.report_failure(FailureContext {
                instance_id,
                user_id,
                entity_type,
                entity_id,
                transcript: Some(&text),
                reason: "No applicable actions were extracted from the voice recording",
                level: sentry::Level::Warning,
            })
            .await;
        }

        Ok(PreparedRecording {
            id,
            instance_id,
            user_id,
            entity_type,
            entity_id,
            added_at,
            text,
            understood,
            update,
            observation_flags,
            comment,
            applied,
            warnings,
        })
    }

    async fn can_comment(&self, user_id: u64) -> Result<bool> {
        let rights = self.iam.get_user_rights(user_id).await?;
        Ok(rights.has_permission(COMMENT_CREATE_PERMISSION))
    }

    async fn record_cost(
        &self,
        instance_id: u64,
        recording_id: u64,
        cost: Option<f64>,
        reason: &str,
    ) {
        let Some(cost) = cost else {
            return;
        };

        let cost_micro_usd = usd_to_micro_usd(cost);

        if let Err(error) = self
            .costs
            .record(
                instance_id,
                cost_micro_usd,
                reason,
                Some(COST_ENTITY_RECORDING),
                Some(recording_id),
            )
            .await
        {
            warn!("Could not record {reason} cost for recording {recording_id}: {error}");
        }
    }

    async fn report_failure(&self, failure: FailureContext<'_>) {
        let FailureContext {
            instance_id,
            user_id,
            entity_type,
            entity_id,
            transcript,
            reason,
            level,
        } = failure;

        // A lookup failure must never mask the original error, so names fall
        // back to "unknown" and the event is still captured.
        let instance_name = self.instance_name(instance_id).await;
        let user_name = self.user_name(user_id).await;
        let transcription = transcript.unwrap_or("").to_string();
        let entity_type = entity_type.as_str().to_string();
        let logged_reason = log_text(reason);
        let logged_transcript = log_text(&transcription);

        match level {
            sentry::Level::Error | sentry::Level::Fatal => error!(
                "Voice processing failed for user {user_id} on {entity_type} {entity_id} (instance {instance_id}): {logged_reason}: {logged_transcript}"
            ),
            sentry::Level::Warning => warn!(
                "Voice processing issue for user {user_id} on {entity_type} {entity_id} (instance {instance_id}): {logged_reason}: {logged_transcript}"
            ),
            sentry::Level::Info | sentry::Level::Debug => debug!(
                "Voice processing note for user {user_id} on {entity_type} {entity_id} (instance {instance_id}): {logged_reason}: {logged_transcript}"
            ),
        }

        sentry::with_scope(
            |scope| {
                scope.set_tag("recording.entity_type", entity_type);
                scope.set_tag("recording.entity_id", entity_id.to_string());
                scope.set_extra("instance_name", instance_name.into());
                scope.set_extra("user_name", user_name.into());
                scope.set_extra("transcription", transcription.into());
                scope.set_extra("reason", reason.to_string().into());
            },
            || {
                sentry::capture_message(reason, level);
            },
        );
    }

    async fn instance_name(&self, instance_id: u64) -> String {
        match self.instances.get(instance_id).await {
            Ok(Some(instance)) => instance.name,
            _ => "unknown".to_string(),
        }
    }

    async fn user_name(&self, user_id: u64) -> String {
        match self.users.get(user_id).await {
            Ok(Some(user)) => user.name,
            _ => "unknown".to_string(),
        }
    }
}

impl Injectable for RecordingService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            recordings: Arc::new(ctx.build::<RecordingRepository>()?),
            trees: Arc::new(ctx.build::<TreeService>()?),
            observations: Arc::new(ctx.build::<ObservationService>()?),
            comments: Arc::new(ctx.build::<CommentService>()?),
            species: Arc::new(ctx.build::<SpeciesService>()?),
            iam: Arc::new(ctx.build::<IamService>()?),
            instances: Arc::new(ctx.build::<InstanceRepository>()?),
            users: Arc::new(ctx.build::<UserRepository>()?),
            costs: Arc::new(ctx.build::<CostRepository>()?),
            openrouter: Arc::new(ctx.build::<OpenRouterClient>()?),
        })
    }
}

/// Escapes control characters so a transcript cannot forge log lines.
fn log_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn audio_format(content_type: &str) -> Result<String> {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    let format = match mime.as_str() {
        "audio/webm" => "webm",
        "audio/ogg" => "ogg",
        "audio/mp4" | "audio/m4a" => "m4a",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/wav" | "audio/x-wav" => "wav",
        "audio/aac" => "aac",
        _ => {
            return Err(Error::BadRequestMessage(format!(
                "Unsupported audio type: {content_type}."
            )));
        }
    };

    Ok(format.to_string())
}

fn sanitize_range(
    value: Option<f64>,
    min: f64,
    max: f64,
    label: &str,
    unit: &str,
    warnings: &mut Vec<String>,
) -> Option<f64> {
    let value = value?;

    if !value.is_finite() || value < min || value > max {
        warnings.push(format!(
            "Ignored {label} {value} {unit}: it is outside the allowed {min} to {max} {unit}."
        ));

        return None;
    }

    Some(value)
}

fn sanitize_state(value: Option<&str>, warnings: &mut Vec<String>) -> Option<TreeState> {
    let raw = value?.trim().to_lowercase();

    if raw.is_empty() {
        return None;
    }

    if !ALLOWED_STATES.contains(&raw.as_str()) {
        warnings.push(format!("Ignored unsupported tree state '{raw}'."));

        return None;
    }

    Some(TreeState::from(raw.as_str()))
}

fn resolve_species<'a>(query: &str, candidates: &'a [Species]) -> Option<&'a str> {
    let query = query.trim();

    if query.is_empty() {
        return None;
    }

    let query = query.to_lowercase();

    candidates.iter().find_map(|species| {
        let matches_name = species.name.to_lowercase() == query;
        let matches_local = species.local.to_lowercase() == query;

        if matches_name || matches_local {
            Some(species.name.as_str())
        } else {
            None
        }
    })
}

fn build_update_request(
    entity_id: u64,
    user_id: u64,
    species: Option<String>,
    height: Option<f64>,
    circumference: Option<f64>,
    diameter: Option<f64>,
    state: Option<TreeState>,
) -> UpdateTreeRequest {
    UpdateTreeRequest {
        id: entity_id,
        lat: None,
        lon: None,
        species,
        notes: None,
        height,
        circumference,
        diameter,
        state,
        user_id,
        year: None,
        address: None,
    }
}

fn is_empty_update(update: &UpdateTreeRequest) -> bool {
    update.lat.is_none()
        && update.lon.is_none()
        && update.species.is_none()
        && update.notes.is_none()
        && update.height.is_none()
        && update.circumference.is_none()
        && update.diameter.is_none()
        && update.state.is_none()
        && update.year.is_none()
        && update.address.is_none()
}

fn is_understood(
    update: &Option<UpdateTreeRequest>,
    observation_flags: &Option<ObservationFlags>,
    comment: &Option<String>,
) -> bool {
    update.is_some() || observation_flags.is_some() || comment.is_some()
}

fn flags_from_names(names: &[String]) -> ObservationFlags {
    let mut flags = ObservationFlags::default();

    for name in names {
        set_flag(&mut flags, name);
    }

    flags
}

fn set_flag(flags: &mut ObservationFlags, name: &str) {
    match name.trim().to_lowercase().as_str() {
        "bark_damage" => flags.bark_damage = true,
        "dry_branches" => flags.dry_branches = true,
        "leaking" => flags.leaking = true,
        "root_damage" => flags.root_damage = true,
        "open_roots" => flags.open_roots = true,
        "topping" => flags.topping = true,
        "fungal_bodies" => flags.fungal_bodies = true,
        "vfork" => flags.vfork = true,
        "cavities" => flags.cavities = true,
        "vines" => flags.vines = true,
        "nests" => flags.nests = true,
        "nesting_boxes" => flags.nesting_boxes = true,
        "bug_holes" => flags.bug_holes = true,
        "inclined" => flags.inclined = true,
        _ => {}
    }
}

fn has_flags(flags: &ObservationFlags) -> bool {
    flags.bark_damage
        || flags.dry_branches
        || flags.leaking
        || flags.root_damage
        || flags.open_roots
        || flags.topping
        || flags.fungal_bodies
        || flags.vfork
        || flags.cavities
        || flags.vines
        || flags.nests
        || flags.nesting_boxes
        || flags.bug_holes
        || flags.inclined
}

fn merge_flags(observation: &Observation, extra: &ObservationFlags) -> ObservationFlags {
    ObservationFlags {
        bark_damage: observation.bark_damage || extra.bark_damage,
        dry_branches: observation.dry_branches || extra.dry_branches,
        leaking: observation.leaking || extra.leaking,
        root_damage: observation.root_damage || extra.root_damage,
        open_roots: observation.open_roots || extra.open_roots,
        topping: observation.topping || extra.topping,
        fungal_bodies: observation.fungal_bodies || extra.fungal_bodies,
        vfork: observation.vfork || extra.vfork,
        cavities: observation.cavities || extra.cavities,
        vines: observation.vines || extra.vines,
        nests: observation.nests || extra.nests,
        nesting_boxes: observation.nesting_boxes || extra.nesting_boxes,
        bug_holes: observation.bug_holes || extra.bug_holes,
        inclined: observation.inclined || extra.inclined,
    }
}

fn observation_flag_names(observation: &Observation) -> Vec<String> {
    let mut names = Vec::new();

    if observation.bark_damage {
        names.push("bark_damage".to_string());
    }

    if observation.dry_branches {
        names.push("dry_branches".to_string());
    }

    if observation.leaking {
        names.push("leaking".to_string());
    }

    if observation.root_damage {
        names.push("root_damage".to_string());
    }

    if observation.open_roots {
        names.push("open_roots".to_string());
    }

    if observation.topping {
        names.push("topping".to_string());
    }

    if observation.fungal_bodies {
        names.push("fungal_bodies".to_string());
    }

    if observation.vfork {
        names.push("vfork".to_string());
    }

    if observation.cavities {
        names.push("cavities".to_string());
    }

    if observation.vines {
        names.push("vines".to_string());
    }

    if observation.nests {
        names.push("nests".to_string());
    }

    if observation.nesting_boxes {
        names.push("nesting_boxes".to_string());
    }

    if observation.bug_holes {
        names.push("bug_holes".to_string());
    }

    if observation.inclined {
        names.push("inclined".to_string());
    }

    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn species(name: &str, local: &str) -> Species {
        Species {
            name: name.to_string(),
            local: local.to_string(),
            keywords: String::new(),
            wikidata_id: String::new(),
        }
    }

    #[test]
    fn test_log_text_escapes_control_characters() {
        assert_eq!(
            log_text("line one\nline two\r\ttabbed\\path"),
            "line one\\nline two\\r\\ttabbed\\\\path"
        );
    }

    #[test]
    fn test_audio_format_maps_and_strips_parameters() {
        assert_eq!(audio_format("audio/webm;codecs=opus").unwrap(), "webm");
        assert_eq!(audio_format("audio/ogg").unwrap(), "ogg");
        assert_eq!(audio_format("audio/mp4").unwrap(), "m4a");
        assert_eq!(audio_format("audio/mpeg").unwrap(), "mp3");
        assert_eq!(audio_format("audio/wav").unwrap(), "wav");
        assert_eq!(audio_format("audio/aac").unwrap(), "aac");
        assert!(matches!(
            audio_format("text/plain"),
            Err(Error::BadRequestMessage(_))
        ));
    }

    #[test]
    fn test_sanitize_range_keeps_valid_and_drops_invalid() {
        let mut warnings = Vec::new();

        assert_eq!(
            sanitize_range(Some(12.0), 0.5, 60.0, "height", "meters", &mut warnings),
            Some(12.0)
        );
        assert!(warnings.is_empty());

        assert_eq!(
            sanitize_range(Some(0.1), 0.5, 60.0, "height", "meters", &mut warnings),
            None
        );
        assert_eq!(
            sanitize_range(Some(61.0), 0.5, 60.0, "height", "meters", &mut warnings),
            None
        );
        assert_eq!(
            sanitize_range(
                Some(f64::NAN),
                MIN_HEIGHT_METERS,
                MAX_HEIGHT_METERS,
                "height",
                "meters",
                &mut warnings
            ),
            None
        );
        assert_eq!(warnings.len(), 3);
    }

    #[test]
    fn test_sanitize_state_allows_only_known_values() {
        let mut warnings = Vec::new();

        assert_eq!(
            sanitize_state(Some("Alive"), &mut warnings),
            Some(TreeState::Alive)
        );
        assert_eq!(
            sanitize_state(Some("stump"), &mut warnings),
            Some(TreeState::Stump)
        );
        assert_eq!(sanitize_state(Some("replaced"), &mut warnings), None);
        assert_eq!(sanitize_state(Some("  "), &mut warnings), None);
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn test_resolve_species_requires_exact_case_insensitive_match() {
        let candidates = vec![
            species("Quercus robur", "Pedunculate oak"),
            species("Tilia cordata", "Small-leaved lime"),
            species("Acer platanoides", "Клён остролистный"),
        ];

        assert_eq!(
            resolve_species("quercus ROBUR", &candidates),
            Some("Quercus robur")
        );
        assert_eq!(
            resolve_species("pedunculate oak", &candidates),
            Some("Quercus robur")
        );
        assert_eq!(
            resolve_species("Клён Остролистный", &candidates),
            Some("Acer platanoides")
        );
        assert_eq!(resolve_species("oak", &candidates), None);
        assert_eq!(resolve_species("Quercus", &candidates), None);
        assert_eq!(resolve_species("  ", &candidates), None);
    }

    #[test]
    fn test_flags_from_names_and_has_flags() {
        let flags = flags_from_names(&[
            "bark_damage".to_string(),
            "vfork".to_string(),
            "not_a_flag".to_string(),
        ]);

        assert!(flags.bark_damage);
        assert!(flags.vfork);
        assert!(!flags.topping);
        assert!(has_flags(&flags));
        assert!(!has_flags(&ObservationFlags::default()));
    }

    #[test]
    fn test_merge_flags_is_additive() {
        let mut current = Observation::empty(1);
        current.bark_damage = true;

        let mut extra = ObservationFlags::default();
        extra.vfork = true;

        let merged = merge_flags(&current, &extra);

        assert!(merged.bark_damage);
        assert!(merged.vfork);
        assert!(!merged.topping);
    }

    #[test]
    fn test_observation_flag_names_lists_active_flags() {
        let mut observation = Observation::empty(1);
        observation.cavities = true;
        observation.inclined = true;

        assert_eq!(
            observation_flag_names(&observation),
            vec!["cavities".to_string(), "inclined".to_string()]
        );
    }

    #[test]
    fn test_is_understood_requires_a_surviving_change() {
        let empty_update = build_update_request(1, 1, None, None, None, None, None);

        assert!(!is_understood(&None, &None, &None));
        assert!(is_understood(&Some(empty_update), &None, &None));
        assert!(is_understood(
            &None,
            &Some(ObservationFlags::default()),
            &None
        ));
        assert!(is_understood(&None, &None, &Some("A note".to_string())));
    }

    #[test]
    fn test_is_empty_update() {
        assert!(is_empty_update(&build_update_request(
            1, 1, None, None, None, None, None
        )));
        assert!(!is_empty_update(&build_update_request(
            1,
            1,
            None,
            Some(12.0),
            None,
            None,
            None
        )));
    }
}
