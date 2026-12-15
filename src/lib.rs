//! OpenRTB 2.5 types for Rust.
//!
//! This crate provides a Rust type for every object in the OpenRTB 2.5 bid
//! request and bid response, with serde attributes that match the wire format
//! described in the specification. Objects that carry required fields or
//! constrained values expose a `validate` method that checks them against the
//! spec.
//!
//! # Building a bid request
//!
//! Every struct implements [`Default`], so set the fields you need and fill
//! the rest with `..Default::default()`. Unset fields are left out of the
//! JSON.
//!
//! ```
//! use rust_rtb::{Banner, BidRequest, Device, Imp, Site};
//!
//! let req = BidRequest {
//!     id: "bid-req-1".into(),
//!     imp: vec![Imp {
//!         id: "imp-1".into(),
//!         banner: Some(Banner { w: 300, h: 250, ..Default::default() }),
//!         bid_floor: 0.5,
//!         bid_floor_cur: "USD".into(),
//!         ..Default::default()
//!     }],
//!     site: Some(Site {
//!         id: "site-1".into(),
//!         domain: "example.com".into(),
//!         page: "https://example.com/article".into(),
//!         ..Default::default()
//!     }),
//!     device: Some(Device {
//!         ua: "Mozilla/5.0".into(),
//!         ip: "192.0.2.1".into(),
//!         ..Default::default()
//!     }),
//!     t_max: 120,
//!     cur: vec!["USD".into()],
//!     ..Default::default()
//! };
//!
//! req.validate()?;
//! let body = serde_json::to_string(&req)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Handling validation errors
//!
//! [`Error`] has one variant per rule. Failures in nested objects are wrapped
//! with context, so the message reads like
//! `invalid impression: impression must have at least one of: banner, video, audio, or native`.
//! [`Error::root_cause`] returns the rule that failed at any depth.
//!
//! ```
//! use rust_rtb::{BidRequest, Error, Imp, Site};
//!
//! let req = BidRequest {
//!     id: "req-1".into(),
//!     imp: vec![Imp { id: "imp-1".into(), ..Default::default() }],
//!     site: Some(Site::default()),
//!     ..Default::default()
//! };
//!
//! match req.validate() {
//!     Err(e) if matches!(e.root_cause(), Error::MissingId | Error::MissingImp) => {
//!         // reject as malformed
//!     }
//!     Err(e) if e.root_cause() == &Error::NoMediaPresent => {
//!         // impression offers no banner, video, audio or native object
//!     }
//!     Err(e) => eprintln!("invalid bid request: {e}"),
//!     Ok(()) => {}
//! }
//! ```
//!
//! # Extensions
//!
//! Every object has an `ext: Option<serde_json::Value>` field for
//! exchange-specific extensions. GDPR consent signalling as defined by the
//! IAB's OpenRTB 2.5 GDPR addendum is carried in [`Regs::ext`] and
//! [`User::ext`].
//!
//! # Zero values
//!
//! As in the specification's wire format, an integer, float, string or list
//! field equal to its zero value is treated as unset and omitted from JSON.
//! Required fields (`id`, `imp`, `mimes`, `price`, ...) are always written.
//!
//! See <https://iabtechlab.com/standards/openrtb/> for the specification.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Returns true when `v` equals its type's default value. Used with
/// `skip_serializing_if` so optional fields are omitted from JSON when unset,
/// matching the specification's "omit when empty" wire format.
#[inline]
pub(crate) fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

mod app;
mod audio;
mod banner;
mod bid;
mod bid_request;
mod bid_response;
mod content;
mod data;
mod deal;
mod device;
mod error;
mod format;
mod geo;
mod imp;
mod metric;
mod native;
mod pmp;
mod producer;
mod publisher;
mod regs;
mod seatbid;
mod segment;
mod site;
mod source;
mod user;
mod video;

pub use app::App;
pub use audio::Audio;
pub use banner::Banner;
pub use bid::Bid;
pub use bid_request::BidRequest;
pub use bid_response::BidResponse;
pub use content::Content;
pub use data::Data;
pub use deal::Deal;
pub use device::Device;
pub use error::{Error, Result};
pub use format::Format;
pub use geo::Geo;
pub use imp::Imp;
pub use metric::Metric;
pub use native::Native;
pub use pmp::Pmp;
pub use producer::Producer;
pub use publisher::Publisher;
pub use regs::Regs;
pub use seatbid::SeatBid;
pub use segment::Segment;
pub use site::Site;
pub use source::Source;
pub use user::User;
pub use video::Video;

// Compile and run the README's examples as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
