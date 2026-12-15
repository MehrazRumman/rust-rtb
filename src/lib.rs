//! OpenRTB 2.5 types for Rust.
//!
//! This crate provides a Rust type for every object in the OpenRTB 2.5 bid
//! request and bid response, with serde attributes that match the wire format
//! described in the specification. Objects that carry required fields or
//! constrained values expose a `validate` method that checks them against the
//! spec.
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
