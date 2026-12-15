use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// A specific deal that was struck a priori between a buyer and a seller
/// (OpenRTB 2.5 section 3.2.12).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Deal {
    /// Unique identifier for the direct deal. Required.
    pub id: String,
    /// Minimum bid for this impression expressed in CPM.
    #[serde(rename = "bidfloor", skip_serializing_if = "crate::is_default")]
    pub bid_floor: f64,
    /// Currency of `bidfloor` using ISO-4217 alpha codes.
    #[serde(rename = "bidfloorcur", skip_serializing_if = "crate::is_default")]
    pub bid_floor_cur: String,
    /// Auction type override for this deal (1 = first price, 2 = second
    /// price plus, 3 = the value passed in `bidfloor` is the agreed upon deal
    /// price).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub at: i64,
    /// Allowed list of buyer seats allowed to bid on this deal.
    #[serde(rename = "wseat", skip_serializing_if = "crate::is_default")]
    pub w_seat: Vec<String>,
    /// Allowed list of advertiser domains allowed to bid on this deal.
    #[serde(rename = "wadomain", skip_serializing_if = "crate::is_default")]
    pub wa_domain: Vec<String>,
    /// Placeholder for exchange-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl Deal {
    /// Validates the deal against OpenRTB 2.5: `id` is required.
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            return Err(Error::MissingDealId);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate() {
        let valid = Deal {
            id: "deal-123".into(),
            bid_floor: 1.5,
            bid_floor_cur: "USD".into(),
            at: 2,
            w_seat: vec!["seat1".into(), "seat2".into()],
            wa_domain: vec!["advertiser.com".into()],
            ..Default::default()
        };
        assert_eq!(valid.validate(), Ok(()));

        let missing = Deal {
            id: String::new(),
            ..valid
        };
        assert_eq!(missing.validate(), Err(Error::MissingDealId));
    }

    #[test]
    fn from_json() {
        let deal: Deal = serde_json::from_str(
            r#"{"id":"deal-123","bidfloor":1.50,"bidfloorcur":"USD","at":2,"wseat":["seat1","seat2"],"wadomain":["advertiser.com"]}"#,
        )
        .unwrap();
        assert_eq!(deal.wa_domain, vec!["advertiser.com"]);
        deal.validate().unwrap();
    }
}
