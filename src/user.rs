use serde::{Deserialize, Serialize};

use crate::{Data, Geo};

/// Information known or derived about the human user of the device, i.e. the
/// audience for advertising (OpenRTB 2.5 section 3.2.20).
///
/// GDPR consent signalling, as defined by the IAB's OpenRTB 2.5 GDPR addendum,
/// is carried in `ext`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct User {
    /// Exchange-specific ID for the user.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Buyer-specific ID for the user as mapped by the exchange.
    #[serde(rename = "buyeruid", skip_serializing_if = "crate::is_default")]
    pub buyer_uid: String,
    /// Year of birth as a 4-digit integer.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub yob: i64,
    /// Gender ("M" = male, "F" = female, "O" = other).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub gender: String,
    /// Comma separated list of keywords, interests, or intent.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub keywords: String,
    /// Optional feature to pass bidder data that was set in the exchange's
    /// cookie.
    #[serde(rename = "customdata", skip_serializing_if = "crate::is_default")]
    pub custom_data: String,
    /// Location of the user's home base defined by their profile.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub geo: Option<Geo>,
    /// Additional user data from data providers.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub data: Vec<Data>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
