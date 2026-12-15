use serde::{Deserialize, Serialize};

/// The nature and behavior of the entity that is the source of the bid
/// request upstream from the exchange (OpenRTB 2.5 section 3.2.2).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    /// Entity responsible for the final impression sale decision
    /// (0 = exchange, 1 = upstream source).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub fd: i64,
    /// Transaction ID that must be common across all participants in this
    /// bid request.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub tid: String,
    /// Payment ID chain string containing embedded syntax described in the
    /// TAG Payment ID Protocol v1.0.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub pchain: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
