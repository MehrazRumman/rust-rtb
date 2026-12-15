use serde::{Deserialize, Serialize};

/// Describes the publisher of the media in which the ad will be displayed
/// (OpenRTB 2.5 section 3.2.15).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Publisher {
    /// Exchange-specific publisher ID.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Publisher name.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub name: String,
    /// IAB content categories that describe the publisher.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cat: Vec<String>,
    /// Highest level domain of the publisher (e.g. "publisher.com").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub domain: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
