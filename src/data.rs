use serde::{Deserialize, Serialize};

use crate::Segment;

/// Additional data about the related object (e.g. user, content) specified by
/// a data provider (OpenRTB 2.5 section 3.2.21).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    /// Exchange-specific ID for the data provider.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Exchange-specific name for the data provider.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub name: String,
    /// Data segments containing the actual data values.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub segment: Vec<Segment>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
