use serde::{Deserialize, Serialize};

/// Legal, governmental, or industry regulations that apply to the request,
/// such as COPPA (OpenRTB 2.5 section 3.2.3).
///
/// GDPR consent signalling, as defined by the IAB's OpenRTB 2.5 GDPR addendum,
/// is carried in `ext`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Regs {
    /// Whether the request is subject to COPPA regulations (0 = no, 1 = yes).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub coppa: i64,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
