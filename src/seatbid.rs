use serde::{Deserialize, Serialize};

use crate::{Bid, Error, Result};

/// One or more bids from a single bidder seat (OpenRTB 2.5 section 4.2.2).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeatBid {
    /// Bids, each relating to an impression. At least one is required.
    #[serde(rename = "bid")]
    pub bids: Vec<Bid>,
    /// ID of the buyer seat on whose behalf this bid is made.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub seat: String,
    /// 0 = impressions can be won individually; 1 = impressions must be won
    /// or lost as a group.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub group: i64,
    /// Placeholder for bidder-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl SeatBid {
    /// Validates the seat bid against OpenRTB 2.5: at least one bid is
    /// required, and every bid is validated.
    pub fn validate(&self) -> Result<()> {
        if self.bids.is_empty() {
            return Err(Error::InvalidBids);
        }
        for bid in &self.bids {
            bid.validate().map_err(Error::wrap(Error::InvalidBid))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bid(price: f64) -> Bid {
        Bid {
            id: "bid-1".into(),
            imp_id: "imp-1".into(),
            price,
            ..Default::default()
        }
    }

    #[test]
    fn validate() {
        let valid = SeatBid {
            seat: "seat-1".into(),
            bids: vec![bid(1.0)],
            ..Default::default()
        };
        assert_eq!(valid.validate(), Ok(()));

        assert_eq!(SeatBid::default().validate(), Err(Error::InvalidBids));

        let err = SeatBid {
            bids: vec![bid(0.0)],
            ..Default::default()
        }
        .validate()
        .unwrap_err();
        assert_eq!(err, Error::InvalidBid(Box::new(Error::InvalidPrice)));
        assert_eq!(
            err.to_string(),
            "invalid bid: bid price must be greater than 0"
        );
    }
}
