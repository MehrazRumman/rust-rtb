use serde::{Deserialize, Serialize};

use crate::{Banner, Error, Result};

/// An in-stream video impression (OpenRTB 2.5 section 3.2.7).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Video {
    /// Content MIME types supported (e.g. "video/mp4"). Required.
    pub mimes: Vec<String>,
    /// Minimum video ad duration in seconds.
    #[serde(rename = "minduration", skip_serializing_if = "crate::is_default")]
    pub min_duration: i64,
    /// Maximum video ad duration in seconds.
    #[serde(rename = "maxduration", skip_serializing_if = "crate::is_default")]
    pub max_duration: i64,
    /// Supported video protocols (OpenRTB 2.5 list 5.8).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub protocols: Vec<i64>,
    /// Supported video protocol. Deprecated in favor of `protocols`.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub protocol: i64,
    /// Width of the video player in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub w: i64,
    /// Height of the video player in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub h: i64,
    /// Start delay in seconds for pre-roll, mid-roll, or post-roll placements
    /// (OpenRTB 2.5 list 5.12).
    #[serde(rename = "startdelay", skip_serializing_if = "crate::is_default")]
    pub start_delay: i64,
    /// Placement type for the impression (OpenRTB 2.5 list 5.9).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub placement: i64,
    /// Whether the impression must be linear, nonlinear, etc. (OpenRTB 2.5
    /// list 5.7).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub linearity: i64,
    /// Whether the player will allow the video to be skipped (0 = no, 1 = yes).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub skip: i64,
    /// Videos of total duration greater than this many seconds can be skippable.
    #[serde(rename = "skipmin", skip_serializing_if = "crate::is_default")]
    pub skip_min: i64,
    /// Number of seconds a video must play before skipping is enabled.
    #[serde(rename = "skipafter", skip_serializing_if = "crate::is_default")]
    pub skip_after: i64,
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
    /// Whether letter-boxing of 4:3 content into a 16:9 window is allowed
    /// (0 = no, 1 = yes). The spec default is 1; as with every integer field
    /// in this crate, 0 is treated as unset and omitted from JSON.
    #[serde(rename = "boxingallowed", skip_serializing_if = "crate::is_default")]
    pub boxing_allowed: i64,
    /// Playback methods that may be in use (OpenRTB 2.5 list 5.10).
    #[serde(rename = "playbackmethod", skip_serializing_if = "crate::is_default")]
    pub playback_method: Vec<i64>,
    /// Event that causes playback to end (OpenRTB 2.5 list 5.11).
    #[serde(rename = "playbackend", skip_serializing_if = "crate::is_default")]
    pub playback_end: i64,
    /// Supported delivery methods (OpenRTB 2.5 list 5.15).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub delivery: Vec<i64>,
    /// Ad position on screen (OpenRTB 2.5 list 5.4).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub pos: i64,
    /// Companion ads, if available.
    #[serde(rename = "companionad", skip_serializing_if = "crate::is_default")]
    pub companion_ad: Vec<Banner>,
    /// Supported API frameworks (OpenRTB 2.5 list 5.6).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub api: Vec<i64>,
    /// Supported VAST companion ad types (OpenRTB 2.5 list 5.14).
    #[serde(rename = "companiontype", skip_serializing_if = "crate::is_default")]
    pub companion_type: Vec<i64>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Video {
    /// Validates the video object against OpenRTB 2.5: `mimes` is required.
    /// `w` and `h` are recommended by section 3.2.7, not required.
    pub fn validate(&self) -> Result<()> {
        if self.mimes.is_empty() {
            return Err(Error::MissingMimesVideo);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let mp4 = vec!["video/mp4".to_string()];
        let cases = [
            (
                "valid video with dimensions",
                Video {
                    mimes: mp4.clone(),
                    w: 640,
                    h: 480,
                    ..Default::default()
                },
                None,
            ),
            (
                "dimensions are optional",
                Video {
                    mimes: mp4,
                    ..Default::default()
                },
                None,
            ),
            (
                "missing mimes",
                Video {
                    w: 640,
                    h: 480,
                    ..Default::default()
                },
                Some(Error::MissingMimesVideo),
            ),
        ];
        for (name, video, want) in cases {
            assert_eq!(video.validate().err(), want, "{name}");
        }
    }
}
