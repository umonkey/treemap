//! Per-instance cost tracking models.

#[cfg(test)]
use crate::infra::database::Attributes;
#[cfg(test)]
use crate::types::Result;

/// Cost reason recorded when classifying an uploaded photo via OpenRouter.
pub const COST_REASON_PHOTO_TAGGING: &str = "photo tagging";

/// Cost reason recorded when processing a panorama via AWS Batch.
pub const COST_REASON_PANORAMA_PROCESSING: &str = "panorama processing";

/// Cost reason recorded when transcribing a voice recording via OpenRouter.
pub const COST_REASON_TRANSCRIPTION: &str = "voice transcription";

/// Cost reason recorded when interpreting a voice transcript via OpenRouter.
pub const COST_REASON_VOICE_INTERPRETATION: &str = "voice interpretation";

/// Cost entity type for file-related costs.
pub const COST_ENTITY_FILE: &str = "file";

/// Cost entity type for voice recording costs.
pub const COST_ENTITY_RECORDING: &str = "recording";

/// Cost entity type for panorama-related costs.
pub const COST_ENTITY_PANORAMA: &str = "panorama";

/// A single recorded cost entry for an instance.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cost {
    pub id: u64,
    pub instance_id: u64,
    pub added_at: u64,
    pub cost_micro_usd: u64,
    pub reason: String,
    pub entity_type: Option<String>,
    pub entity_id: Option<u64>,
}

#[cfg(test)]
impl Cost {
    /// Construct a `Cost` from database attributes.
    pub fn from_attributes(attributes: &Attributes) -> Result<Self> {
        Ok(Self {
            id: attributes.require_u64("id")?,
            instance_id: attributes.require_u64("instance_id")?,
            added_at: attributes.require_u64("added_at")?,
            cost_micro_usd: attributes.require_u64("cost_micro_usd")?,
            reason: attributes.require_string("reason")?,
            entity_type: attributes.get_string("entity_type")?,
            entity_id: attributes.get_u64("entity_id")?,
        })
    }
}

/// Convert a USD amount to micro-USD, clamping negative or non-finite inputs to zero.
pub fn usd_to_micro_usd(usd: f64) -> u64 {
    if !usd.is_finite() {
        return 0;
    }

    (usd.max(0.0) * 1_000_000.0).round() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usd_to_micro_usd_rounding() {
        assert_eq!(usd_to_micro_usd(0.0), 0);
        assert_eq!(usd_to_micro_usd(0.000123), 123);
        assert_eq!(usd_to_micro_usd(0.0000004), 0);
        assert_eq!(usd_to_micro_usd(0.0000005), 1);
        assert_eq!(usd_to_micro_usd(1.25), 1_250_000);
    }

    #[test]
    fn test_usd_to_micro_usd_negative_and_non_finite() {
        assert_eq!(usd_to_micro_usd(-0.5), 0);
        assert_eq!(usd_to_micro_usd(-0.0), 0);
        assert_eq!(usd_to_micro_usd(f64::NAN), 0);
        assert_eq!(usd_to_micro_usd(f64::INFINITY), 0);
        assert_eq!(usd_to_micro_usd(f64::NEG_INFINITY), 0);
    }
}
