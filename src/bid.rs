use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// An offer to buy a specific impression under certain business terms
/// (OpenRTB 2.5 section 4.2.3).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bid {
    /// Bidder generated bid ID to assist with logging and tracking. Required.
    pub id: String,
    /// ID of the impression object in the related bid request. Required.
    #[serde(rename = "impid")]
    pub imp_id: String,
    /// Bid price expressed as CPM. Required; must be greater than 0.
    pub price: f64,
    /// Win notice URL called by the exchange if the bid wins.
    #[serde(rename = "nurl", skip_serializing_if = "crate::is_default")]
    pub nurl: String,
    /// Billing notice URL called by the exchange when a winning bid becomes
    /// billable.
    #[serde(rename = "burl", skip_serializing_if = "crate::is_default")]
    pub burl: String,
    /// Loss notice URL called by the exchange when a bid is known to have
    /// been lost.
    #[serde(rename = "lurl", skip_serializing_if = "crate::is_default")]
    pub lurl: String,
    /// Optional means of conveying ad markup in case the bid wins.
    #[serde(rename = "adm", skip_serializing_if = "crate::is_default")]
    pub adm: String,
    /// ID of a preloaded ad to be served if the bid wins.
    #[serde(rename = "adid", skip_serializing_if = "crate::is_default")]
    pub ad_id: String,
    /// Advertiser domain for block list checking (e.g. "ford.com").
    #[serde(rename = "adomain", skip_serializing_if = "crate::is_default")]
    pub adomain: Vec<String>,
    /// Platform-specific application identifier intended to be unique to the
    /// app and independent of the exchange.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub bundle: String,
    /// URL without cache-busting to an image that is representative of the
    /// content of the campaign for ad quality/safety checking.
    #[serde(rename = "iurl", skip_serializing_if = "crate::is_default")]
    pub iurl: String,
    /// Campaign ID to assist with ad quality checking.
    #[serde(rename = "cid", skip_serializing_if = "crate::is_default")]
    pub cid: String,
    /// Creative ID to assist with ad quality checking.
    #[serde(rename = "crid", skip_serializing_if = "crate::is_default")]
    pub crid: String,
    /// Tactic ID to enable buyers to label bids for reporting to the exchange.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub tactic: String,
    /// IAB content categories of the creative.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cat: Vec<String>,
    /// Set of attributes describing the creative (OpenRTB 2.5 list 5.3).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub attr: Vec<i64>,
    /// API required by the markup if applicable (OpenRTB 2.5 list 5.6).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub api: i64,
    /// Video response protocol of the markup if applicable (OpenRTB 2.5
    /// list 5.8).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub protocol: i64,
    /// Creative media rating per IQG guidelines (OpenRTB 2.5 list 5.19).
    #[serde(rename = "qagmediarating", skip_serializing_if = "crate::is_default")]
    pub qag_media_rating: i64,
    /// Language of the creative using ISO-639-1-alpha-2.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub language: String,
    /// Reference to the `deal.id` from the bid request if this bid pertains
    /// to a private marketplace direct deal.
    #[serde(rename = "dealid", skip_serializing_if = "crate::is_default")]
    pub deal_id: String,
    /// Width of the creative in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub w: i64,
    /// Height of the creative in device independent pixels.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub h: i64,
    /// Relative width of the creative when expressing size as a ratio.
    #[serde(rename = "wratio", skip_serializing_if = "crate::is_default")]
    pub w_ratio: i64,
    /// Relative height of the creative when expressing size as a ratio.
    #[serde(rename = "hratio", skip_serializing_if = "crate::is_default")]
    pub h_ratio: i64,
    /// Advisory number of seconds the bidder is willing to wait between the
    /// auction and the actual impression.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub exp: i64,
    /// Placeholder for bidder-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Bid {
    /// Validates the bid against OpenRTB 2.5: `id` and `impid` are required
    /// and `price` must be greater than 0.
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            return Err(Error::MissingBidId);
        }
        if self.imp_id.is_empty() {
            return Err(Error::MissingImpId);
        }
        // A NaN price is rejected too.
        if self.price.is_nan() || self.price <= 0.0 {
            return Err(Error::InvalidPrice);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> Bid {
        Bid {
            id: "bid-1".into(),
            imp_id: "imp-1".into(),
            price: 1.5,
            ..Default::default()
        }
    }

    #[test]
    fn validate() {
        let cases = [
            ("valid bid", valid(), None),
            (
                "missing id",
                Bid {
                    id: String::new(),
                    ..valid()
                },
                Some(Error::MissingBidId),
            ),
            (
                "missing impression id",
                Bid {
                    imp_id: String::new(),
                    ..valid()
                },
                Some(Error::MissingImpId),
            ),
            (
                "invalid price",
                Bid {
                    price: 0.0,
                    ..valid()
                },
                Some(Error::InvalidPrice),
            ),
            (
                "negative price",
                Bid {
                    price: -1.0,
                    ..valid()
                },
                Some(Error::InvalidPrice),
            ),
            (
                "nan price",
                Bid {
                    price: f64::NAN,
                    ..valid()
                },
                Some(Error::InvalidPrice),
            ),
        ];
        for (name, bid, want) in cases {
            assert_eq!(bid.validate().err(), want, "{name}");
        }
    }

    #[test]
    fn json_keys() {
        let json = serde_json::to_string(&valid()).unwrap();
        assert_eq!(json, r#"{"id":"bid-1","impid":"imp-1","price":1.5}"#);
    }
}
