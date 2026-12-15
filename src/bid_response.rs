use serde::{Deserialize, Serialize};

use crate::{Error, Result, SeatBid};

/// The top-level bid response object (OpenRTB 2.5 section 4.2.1).
///
/// A response with no seat bids signals no-bid; `nbr` may carry the reason.
///
/// ```
/// use rust_rtb::BidResponse;
///
/// let body = r#"{"id":"req-1","seatbid":[{"seat":"buyer-1","bid":[{"id":"b1","impid":"imp-1","price":1.25}]}],"cur":"USD"}"#;
///
/// let resp: BidResponse = serde_json::from_str(body)?;
/// resp.validate()?;
///
/// for seat in &resp.seat_bids {
///     for bid in &seat.bids {
///         println!("{} bid {:.2} {} on {}", seat.seat, bid.price, resp.cur, bid.imp_id);
///     }
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BidResponse {
    /// ID of the bid request to which this is a response. Required.
    pub id: String,
    /// Seat bids. Empty for a no-bid response.
    #[serde(rename = "seatbid", skip_serializing_if = "crate::is_default")]
    pub seat_bids: Vec<SeatBid>,
    /// Bidder generated response ID to assist with logging and tracking.
    #[serde(rename = "bidid", skip_serializing_if = "crate::is_default")]
    pub bid_id: String,
    /// Bid currency using ISO-4217 alpha codes. The spec default is "USD".
    #[serde(skip_serializing_if = "crate::is_default")]
    pub cur: String,
    /// Optional feature to allow a bidder to set data in the exchange's
    /// cookie.
    #[serde(rename = "customdata", skip_serializing_if = "crate::is_default")]
    pub custom_data: String,
    /// Reason for not bidding (OpenRTB 2.5 list 5.24).
    #[serde(skip_serializing_if = "crate::is_default")]
    pub nbr: i64,
    /// Placeholder for bidder-specific extensions.
    #[serde(skip_serializing_if = "crate::is_default")]
    pub ext: Option<serde_json::Value>,
}

impl BidResponse {
    /// Validates the bid response against OpenRTB 2.5: `id` is required and
    /// every seat bid, and every bid within it, is validated. No seat bids is
    /// a valid no-bid response.
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() {
            return Err(Error::MissingResponseId);
        }
        for seat_bid in &self.seat_bids {
            seat_bid
                .validate()
                .map_err(Error::wrap(Error::InvalidSeatBid))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Bid;

    fn seat(bids: Vec<Bid>) -> SeatBid {
        SeatBid {
            bids,
            ..Default::default()
        }
    }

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
        let base = BidResponse {
            id: "resp-1".into(),
            ..Default::default()
        };
        let cases = [
            (
                "valid response",
                BidResponse {
                    seat_bids: vec![seat(vec![bid(1.0)])],
                    ..base.clone()
                },
                None,
            ),
            ("valid no-bid response", base.clone(), None),
            (
                "missing id",
                BidResponse {
                    id: String::new(),
                    ..base.clone()
                },
                Some(Error::MissingResponseId),
            ),
            (
                "seatbid without bids",
                BidResponse {
                    seat_bids: vec![seat(vec![])],
                    ..base.clone()
                },
                Some(Error::InvalidBids),
            ),
            (
                "invalid nested bid",
                BidResponse {
                    seat_bids: vec![seat(vec![bid(0.0)])],
                    ..base
                },
                Some(Error::InvalidPrice),
            ),
        ];
        for (name, resp, want) in cases {
            let got = resp.validate().err();
            assert_eq!(got.as_ref().map(Error::root_cause), want.as_ref(), "{name}");
        }
    }

    #[test]
    fn no_bid_omits_seatbid() {
        let resp = BidResponse {
            id: "resp-1".into(),
            nbr: 2,
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_string(&resp).unwrap(),
            r#"{"id":"resp-1","nbr":2}"#
        );
    }
}
