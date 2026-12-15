use std::fmt;

/// A validation error returned by the `validate` methods in this crate.
///
/// Leaf variants describe the rule that failed. Errors found in a nested
/// object are wrapped in a context variant (for example
/// [`Error::InvalidImp`] around [`Error::InvalidBanner`] around
/// [`Error::InvalidBannerDimensions`]), so the message reads
/// `invalid impression: invalid banner: banner must have either w/h or format specified`.
///
/// Use [`Error::root_cause`] to match the underlying rule at any depth:
///
/// ```
/// use rust_rtb::Error;
///
/// let err = Error::InvalidImp(Box::new(Error::InvalidBanner(Box::new(
///     Error::InvalidBannerDimensions,
/// ))));
/// assert_eq!(err.root_cause(), &Error::InvalidBannerDimensions);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    // BidRequest
    /// The bid request has no `id`.
    MissingId,
    /// The bid request has no impressions.
    MissingImp,
    /// The bid request contains both a `site` and an `app` object.
    SiteAndApp,
    /// The bid request contains neither a `site` nor an `app` object.
    MissingSiteOrApp,
    /// Two impressions in the bid request share the given `id`.
    DuplicateImpId(String),

    // Imp
    /// An impression has no `id`.
    ImpMissingId,
    /// `imp.instl` is not 0 or 1.
    InvalidInstl,
    /// `imp.clickbrowser` is not 0 or 1.
    InvalidClickBrowser,
    /// `imp.secure` is not 0 or 1.
    InvalidSecure,
    /// The impression offers no banner, video, audio or native object.
    NoMediaPresent,
    /// `imp.bidfloor` is negative.
    InvalidBidFloor,
    /// `imp.bidfloor` is positive but `imp.bidfloorcur` is empty.
    MissingBidFloorCur,

    // Banner
    /// The banner has neither `w`/`h` nor any `format`.
    InvalidBannerDimensions,
    /// `banner.topframe` is not 0 or 1.
    InvalidTopFrame,
    /// `banner.vcm` is not 0 or 1.
    InvalidVcm,
    /// A `banner.expdir` value is outside 1 to 6.
    InvalidExpDir,

    // Video, Audio, Native, Metric
    /// The video object has no `mimes`.
    MissingMimesVideo,
    /// The audio object has no `mimes`.
    MissingMimesAudio,
    /// The native object has no `request`.
    MissingRequest,
    /// The metric has no `type`.
    MissingType,

    // App
    /// `app.privacypolicy` is not 0 or 1.
    InvalidPrivacyPolicy,
    /// `app.paid` is not 0 or 1.
    InvalidPaid,

    // Deal
    /// The deal has no `id`.
    MissingDealId,

    // BidResponse, SeatBid, Bid
    /// The bid response has no `id`.
    MissingResponseId,
    /// The seat bid contains no bids.
    InvalidBids,
    /// The bid has no `id`.
    MissingBidId,
    /// The bid has no `impid`.
    MissingImpId,
    /// The bid price is not greater than 0.
    InvalidPrice,

    // Context wrappers
    /// The `app` object is invalid.
    InvalidApp(Box<Error>),
    /// An impression is invalid.
    InvalidImp(Box<Error>),
    /// An impression's banner object is invalid.
    InvalidBanner(Box<Error>),
    /// An impression's video object is invalid.
    InvalidVideo(Box<Error>),
    /// An impression's audio object is invalid.
    InvalidAudio(Box<Error>),
    /// An impression's native object is invalid.
    InvalidNative(Box<Error>),
    /// An impression's metric object is invalid.
    InvalidMetric(Box<Error>),
    /// A deal in an impression's private marketplace is invalid.
    InvalidDeal(Box<Error>),
    /// A seat bid in the response is invalid.
    InvalidSeatBid(Box<Error>),
    /// A bid in a seat bid is invalid.
    InvalidBid(Box<Error>),
}

impl Error {
    /// Returns the wrapped error for a context variant, or `None` for a leaf.
    pub fn inner(&self) -> Option<&Error> {
        match self {
            Error::InvalidApp(e)
            | Error::InvalidImp(e)
            | Error::InvalidBanner(e)
            | Error::InvalidVideo(e)
            | Error::InvalidAudio(e)
            | Error::InvalidNative(e)
            | Error::InvalidMetric(e)
            | Error::InvalidDeal(e)
            | Error::InvalidSeatBid(e)
            | Error::InvalidBid(e) => Some(e),
            _ => None,
        }
    }

    /// Follows context variants down to the rule that failed.
    pub fn root_cause(&self) -> &Error {
        let mut cur = self;
        while let Some(next) = cur.inner() {
            cur = next;
        }
        cur
    }

    pub(crate) fn wrap(f: fn(Box<Error>) -> Error) -> impl FnOnce(Error) -> Error {
        move |e| f(Box::new(e))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Error::MissingId => "bid request missing required ID",
            Error::MissingImp => "bid request missing required impressions",
            Error::SiteAndApp => "bid request cannot contain both site and app",
            Error::MissingSiteOrApp => "bid request must contain either site or app",
            Error::DuplicateImpId(id) => {
                return write!(f, "bid request contains duplicate impression IDs: {id:?}")
            }

            Error::ImpMissingId => "impression missing required ID",
            Error::InvalidInstl => "invalid instl value, must be 0 or 1",
            Error::InvalidClickBrowser => "invalid clickbrowser value, must be 0 or 1",
            Error::InvalidSecure => "invalid secure value, must be 0 or 1",
            Error::NoMediaPresent => {
                "impression must have at least one of: banner, video, audio, or native"
            }
            Error::InvalidBidFloor => "bidfloor must be >= 0",
            Error::MissingBidFloorCur => "bidfloorcur is required when bidfloor > 0",

            Error::InvalidBannerDimensions => "banner must have either w/h or format specified",
            Error::InvalidTopFrame => "banner topframe must be 0 or 1",
            Error::InvalidVcm => "banner vcm must be 0 or 1",
            Error::InvalidExpDir => "banner expdir values must be between 1 and 6",

            Error::MissingMimesVideo => "video mimes are required",
            Error::MissingMimesAudio => "audio missing required MIMEs",
            Error::MissingRequest => "native request field is required",
            Error::MissingType => "metric type is required",

            Error::InvalidPrivacyPolicy => "app privacy policy must be 0 or 1",
            Error::InvalidPaid => "app paid field must be 0 or 1",

            Error::MissingDealId => "deal missing required ID",

            Error::MissingResponseId => "bid response missing required ID",
            Error::InvalidBids => "seatbid must contain at least one bid",
            Error::MissingBidId => "bid missing required ID",
            Error::MissingImpId => "bid missing required impression ID",
            Error::InvalidPrice => "bid price must be greater than 0",

            Error::InvalidApp(e) => return write!(f, "invalid app: {e}"),
            Error::InvalidImp(e) => return write!(f, "invalid impression: {e}"),
            Error::InvalidBanner(e) => return write!(f, "invalid banner: {e}"),
            Error::InvalidVideo(e) => return write!(f, "invalid video: {e}"),
            Error::InvalidAudio(e) => return write!(f, "invalid audio: {e}"),
            Error::InvalidNative(e) => return write!(f, "invalid native: {e}"),
            Error::InvalidMetric(e) => return write!(f, "invalid metric: {e}"),
            Error::InvalidDeal(e) => return write!(f, "invalid deal: {e}"),
            Error::InvalidSeatBid(e) => return write!(f, "invalid seatbid: {e}"),
            Error::InvalidBid(e) => return write!(f, "invalid bid: {e}"),
        };
        f.write_str(msg)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.inner()
            .map(|e| e as &(dyn std::error::Error + 'static))
    }
}

/// Shorthand for `Result<T, rust_rtb::Error>`.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_display_and_root_cause() {
        let err = Error::InvalidImp(Box::new(Error::InvalidBanner(Box::new(
            Error::InvalidBannerDimensions,
        ))));
        assert_eq!(
            err.to_string(),
            "invalid impression: invalid banner: banner must have either w/h or format specified"
        );
        assert_eq!(err.root_cause(), &Error::InvalidBannerDimensions);
        assert!(std::error::Error::source(&err).is_some());
    }

    #[test]
    fn duplicate_imp_id_message() {
        assert_eq!(
            Error::DuplicateImpId("imp-1".into()).to_string(),
            "bid request contains duplicate impression IDs: \"imp-1\""
        );
    }
}
