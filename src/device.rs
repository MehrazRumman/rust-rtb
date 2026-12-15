use serde::{Deserialize, Serialize};

use crate::Geo;

/// Information pertaining to the device through which the user is
/// interacting (OpenRTB 2.5 section 3.2.18).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Device {
    /// Browser user agent string.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ua: String,
    /// Location of the device, assumed to be the user's current location.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub geo: Option<Geo>,
    /// Standard "Do Not Track" flag (0 = tracking unrestricted, 1 = do not track).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub dnt: i64,
    /// "Limit Ad Tracking" signal (0 = unrestricted, 1 = limited).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub lmt: i64,
    /// IPv4 address closest to the device.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ip: String,
    /// IPv6 address closest to the device.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ipv6: String,
    /// General type of device (OpenRTB 2.5 list 5.21).
    #[serde(rename = "devicetype", skip_serializing_if = "crate::is_default")]
    pub device_type: i64,
    /// Device make (e.g. "Apple").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub make: String,
    /// Device model (e.g. "iPhone").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub model: String,
    /// Device operating system (e.g. "iOS").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub os: String,
    /// Device operating system version (e.g. "3.1.2").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub osv: String,
    /// Hardware version of the device (e.g. "5S" for iPhone 5S).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub hwv: String,
    /// Physical height of the screen in pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub h: i64,
    /// Physical width of the screen in pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub w: i64,
    /// Screen size as pixels per linear inch.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ppi: i64,
    /// Ratio of physical pixels to device independent pixels.
    #[serde(rename = "pxratio", skip_serializing_if = "crate::is_default")]
    pub px_ratio: f64,
    /// Support for JavaScript (0 = no, 1 = yes).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub js: i64,
    /// Whether the geolocation API will be available to JavaScript code
    /// running in the banner (0 = no, 1 = yes).
    #[serde(rename = "geofetch", skip_serializing_if = "crate::is_default")]
    pub geo_fetch: i64,
    /// Version of Flash supported by the browser.
    #[serde(rename = "flashver", skip_serializing_if = "crate::is_default")]
    pub flash_ver: String,
    /// Browser language using ISO-639-1-alpha-2.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub language: String,
    /// Carrier or ISP (e.g. "VERIZON").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub carrier: String,
    /// Mobile carrier as the concatenated MCC-MNC code (e.g. "310-005").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub mccmnc: String,
    /// Network connection type (OpenRTB 2.5 list 5.22).
    #[serde(rename = "connectiontype", skip_serializing_if = "crate::is_default")]
    pub connection_type: i64,
    /// ID sanctioned for advertiser use in the clear (i.e. not hashed).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ifa: String,
    /// Hardware device ID (e.g. IMEI) hashed via SHA1.
    #[serde(rename = "didsha1", skip_serializing_if = "crate::is_default")]
    pub did_sha1: String,
    /// Hardware device ID (e.g. IMEI) hashed via MD5.
    #[serde(rename = "didmd5", skip_serializing_if = "crate::is_default")]
    pub did_md5: String,
    /// Platform device ID (e.g. Android ID) hashed via SHA1.
    #[serde(rename = "dpidsha1", skip_serializing_if = "crate::is_default")]
    pub dpid_sha1: String,
    /// Platform device ID (e.g. Android ID) hashed via MD5.
    #[serde(rename = "dpidmd5", skip_serializing_if = "crate::is_default")]
    pub dpid_md5: String,
    /// MAC address of the device hashed via SHA1.
    #[serde(rename = "macsha1", skip_serializing_if = "crate::is_default")]
    pub mac_sha1: String,
    /// MAC address of the device hashed via MD5.
    #[serde(rename = "macmd5", skip_serializing_if = "crate::is_default")]
    pub mac_md5: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
