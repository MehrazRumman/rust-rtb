use serde::{Deserialize, Serialize};

use crate::Deal;

/// The private marketplace container for direct deals between buyers and
/// sellers that may pertain to this impression (OpenRTB 2.5 section 3.2.11).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pmp {
    /// Indicator of auction eligibility to seats named in the deals
    /// (0 = all bids accepted, 1 = bids restricted to the deals specified).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub private_auction: i64,
    /// Deals that apply to this impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub deals: Vec<Deal>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
