use serde::{Deserialize, Serialize};

/// An allowed size (`w` and `h`) or flexible ratio (`wratio`, `hratio` and
/// `wmin`) for a banner impression (OpenRTB 2.5 section 3.2.10).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Format {
    /// Width in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub w: i64,
    /// Height in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub h: i64,
    /// Relative width when expressing size as a ratio.
    #[serde(rename = "wratio", skip_serializing_if = "crate::is_default")]
    pub w_ratio: i64,
    /// Relative height when expressing size as a ratio.
    #[serde(rename = "hratio", skip_serializing_if = "crate::is_default")]
    pub h_ratio: i64,
    /// Minimum width in device independent pixels at which the ad will be
    /// displayed when the size is expressed as a ratio.
    #[serde(rename = "wmin", skip_serializing_if = "crate::is_default")]
    pub w_min: i64,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
