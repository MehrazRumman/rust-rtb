use serde::{Deserialize, Serialize};

/// A key-value pair conveying specific units of data provided by a [`Data`](crate::Data)
/// object (OpenRTB 2.5 section 3.2.22).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Segment {
    /// ID of the data segment specific to the data provider.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Name of the data segment specific to the data provider.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub name: String,
    /// String representation of the data segment value.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub value: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
