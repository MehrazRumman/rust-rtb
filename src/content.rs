use serde::{Deserialize, Serialize};

use crate::{Data, Producer};

/// The content in which the impression will appear, which may be syndicated
/// or non-syndicated (OpenRTB 2.5 section 3.2.16).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Content {
    /// ID uniquely identifying the content.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub id: String,
    /// Episode number.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub episode: i64,
    /// Content title.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub title: String,
    /// Content series.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub series: String,
    /// Content season.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub season: String,
    /// Artist credited with the content.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub artist: String,
    /// Genre that best describes the content.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub genre: String,
    /// Album to which the content belongs (typically for audio).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub album: String,
    /// International Standard Recording Code conforming to ISO-3901.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub isrc: String,
    /// Details about the content producer.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub producer: Option<Producer>,
    /// URL of the content, for buy-side contextualization or review.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub url: String,
    /// IAB content categories that describe the content.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cat: Vec<String>,
    /// Production quality (OpenRTB 2.5 list 5.13).
    #[serde(rename = "prodq", skip_serializing_if = "crate::is_default")]
    pub prod_q: i64,
    /// Video quality. Deprecated in OpenRTB 2.5 in favor of `prodq`.
    #[serde(rename = "videoquality", skip_serializing_if = "crate::is_default")]
    pub video_quality: i64,
    /// Type of content (OpenRTB 2.5 list 5.18).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub context: i64,
    /// Content rating (e.g. MPAA).
    #[serde(rename = "contentrating", skip_serializing_if = "crate::is_default")]
    pub content_rating: String,
    /// User rating of the content (e.g. number of stars, likes).
    #[serde(rename = "userrating", skip_serializing_if = "crate::is_default")]
    pub user_rating: String,
    /// Media rating per IQG guidelines (OpenRTB 2.5 list 5.19).
    #[serde(rename = "qagmediarating", skip_serializing_if = "crate::is_default")]
    pub qag_media_rating: i64,
    /// Comma separated list of keywords describing the content.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub keywords: String,
    /// Whether the content is live (0 = not live, 1 = live).
    #[serde(rename = "livestream", skip_serializing_if = "crate::is_default")]
    pub live_stream: i64,
    /// Source relationship (0 = indirect, 1 = direct).
    #[serde(
        rename = "sourcerelationship",
        skip_serializing_if = "crate::is_default"
    )]
    pub source_relationship: i64,
    /// Length of content in seconds.
    #[serde(rename = "len", skip_serializing_if = "crate::is_default")]
    pub length: i64,
    /// Content language using ISO-639-1-alpha-2.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub language: String,
    /// Whether the content is embeddable (0 = no, 1 = yes).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub embeddable: i64,
    /// Additional content data from data providers.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub data: Vec<Data>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}
