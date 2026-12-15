use serde::{Deserialize, Serialize};

use crate::{Content, Publisher};

/// The website in which the ad will be shown. Only applicable and
/// recommended for websites, not native apps (OpenRTB 2.5 section 3.2.13).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Site {
    /// Exchange-specific site ID.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Site name.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub name: String,
    /// Domain of the site (e.g. "mysite.foo.com").
    #[serde(skip_serializing_if = "crate::is_default")]
    pub domain: String,
    /// IAB content categories of the site.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cat: Vec<String>,
    /// IAB content categories that describe the current section of the site.
    #[serde(rename = "sectioncat", skip_serializing_if = "crate::is_default")]
    pub section_cat: Vec<String>,
    /// IAB content categories that describe the current page or view.
    #[serde(rename = "pagecat", skip_serializing_if = "crate::is_default")]
    pub page_cat: Vec<String>,
    /// URL of the page where the impression will be shown.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub page: String,
    /// Referrer URL that caused navigation to the current page.
    #[serde(rename = "ref", skip_serializing_if = "crate::is_default")]
    pub referrer: String,
    /// Search string that caused navigation to the current page.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub search: String,
    /// Whether the site is mobile optimized (0 = no, 1 = yes).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub mobile: i64,
    /// Whether the site has a privacy policy (0 = no, 1 = yes).
    #[serde(rename = "privacypolicy", skip_serializing_if = "crate::is_default")]
    pub privacy_policy: i64,
    /// Details about the publisher of the site.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub publisher: Option<Publisher>,
    /// Details about the content within the site.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub content: Option<Content>,
    /// Comma separated list of keywords about the site.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub keywords: String,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
