use serde::{Deserialize, Serialize};

use crate::{Banner, Error, Result};

/// An audio type impression (OpenRTB 2.5 section 3.2.8).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audio {
    /// Content MIME types supported (e.g. "audio/mp4"). Required.
    pub mimes: Vec<String>,
    /// Minimum audio ad duration in seconds.
    #[serde(rename = "minduration", skip_serializing_if = "crate::is_default")]
    pub min_duration: i64,
    /// Maximum audio ad duration in seconds.
    #[serde(rename = "maxduration", skip_serializing_if = "crate::is_default")]
    pub max_duration: i64,
    /// Supported audio protocols (OpenRTB 2.5 list 5.8).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub protocols: Vec<i64>,
    /// Start delay in seconds for pre-roll, mid-roll, or post-roll placements
    /// (OpenRTB 2.5 list 5.12).
    #[serde(rename = "startdelay", skip_serializing_if = "crate::is_default")]
    pub start_delay: i64,
    /// Sequence number of the ad when multiple ads may be shown in a pod.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub sequence: i64,
    /// Blocked creative attributes (OpenRTB 2.5 list 5.3).
    #[serde(rename = "battr", skip_serializing_if = "crate::is_default")]
    pub b_attr: Vec<i64>,
    /// Maximum extended ad duration if extension is allowed.
    #[serde(rename = "maxextended", skip_serializing_if = "crate::is_default")]
    pub max_extended: i64,
    /// Minimum bit rate in Kbps.
    #[serde(rename = "minbitrate", skip_serializing_if = "crate::is_default")]
    pub min_bitrate: i64,
    /// Maximum bit rate in Kbps.
    #[serde(rename = "maxbitrate", skip_serializing_if = "crate::is_default")]
    pub max_bitrate: i64,
    /// Supported delivery methods (OpenRTB 2.5 list 5.15).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub delivery: Vec<i64>,
    /// Companion ads, if available.
    #[serde(rename = "companionad", skip_serializing_if = "crate::is_default")]
    pub companion_ad: Vec<Banner>,
    /// Supported API frameworks (OpenRTB 2.5 list 5.6).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub api: Vec<i64>,
    /// Supported DAAST companion ad types (OpenRTB 2.5 list 5.14).
    #[serde(rename = "companiontype", skip_serializing_if = "crate::is_default")]
    pub companion_type: Vec<i64>,
    /// Maximum number of ads that can be played in an ad pod.
    #[serde(rename = "maxseq", skip_serializing_if = "crate::is_default")]
    pub max_seq: i64,
    /// Type of audio feed (OpenRTB 2.5 list 5.16).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub feed: i64,
    /// Whether the ad is stitched with audio content (0 = no, 1 = yes).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub stitched: i64,
    /// Volume normalization mode (OpenRTB 2.5 list 5.17).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub nvol: i64,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Audio {
    /// Validates the audio object against OpenRTB 2.5: `mimes` is required.
    pub fn validate(&self) -> Result<()> {
        if self.mimes.is_empty() {
            return Err(Error::MissingMimesAudio);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let valid = Audio {
            mimes: vec!["audio/mp3".into()],
            sequence: 1,
            feed: 1,
            nvol: 50,
            ..Default::default()
        };
        assert_eq!(valid.validate(), Ok(()));
        assert_eq!(
            Audio::default().validate(),
            Err(Error::MissingMimesAudio)
        );
    }

    #[test]
    fn from_json() {
        let audio: Audio = serde_json::from_str(
            r#"{"mimes":["audio/mp3"],"minduration":5,"maxduration":30,"startdelay":0,"sequence":1,"feed":1,"stitched":0,"nvol":50}"#,
        )
        .unwrap();
        assert_eq!(audio.nvol, 50);
        audio.validate().unwrap();
    }
}
