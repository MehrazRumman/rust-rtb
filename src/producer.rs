use serde::{Deserialize, Serialize};

/// Defines the producer of the content in which the ad will be shown
/// (OpenRTB 2.5 section 3.2.17).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Producer {
    /// Exchange-specific producer ID.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Producer name.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub name: String,
    /// IAB content categories that describe the producer.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cat: Vec<String>,
    /// Highest level domain of the producer (e.g. "producer.com").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub domain: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
