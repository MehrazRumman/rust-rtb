use serde::{Deserialize, Serialize};

/// Geographic location information for a device or user (OpenRTB 2.5
/// section 3.2.19).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Geo {
    /// Latitude from -90.0 to +90.0, where negative is south.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub lat: f64,
    /// Longitude from -180.0 to +180.0, where negative is west.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub lon: f64,
    /// Source of location data (1 = GPS, 2 = IP, 3 = user provided).
    #[serde(rename = "type", skip_serializing_if = "crate::is_default")]
    pub kind: i64,
    /// Estimated location accuracy in meters.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub accuracy: i64,
    /// Seconds since the geolocation fix was established.
    #[serde(rename = "lastfix", skip_serializing_if = "crate::is_default")]
    pub last_fix: i64,
    /// Service or provider used to determine geolocation from IP address.
    #[serde(rename = "ipservice", skip_serializing_if = "crate::is_default")]
    pub ip_service: i64,
    /// Country code using ISO-3166-1-alpha-3.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub country: String,
    /// Region code using ISO-3166-2.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub region: String,
    /// Region of a country using FIPS 10-4 notation.
    #[serde(rename = "regionfips104", skip_serializing_if = "crate::is_default")]
    pub region_fips104: String,
    /// Google metro code.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub metro: String,
    /// City using United Nations Code for Trade & Transport Locations.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub city: String,
    /// Zip or postal code.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub zip: String,
    /// Local time as the number +/- of minutes from UTC.
    #[serde(rename = "utcoffset", skip_serializing_if = "crate::is_default")]
    pub utc_offset: i64,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
