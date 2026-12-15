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

mod data;
mod error;
mod geo;
mod producer;
mod publisher;
mod regs;
mod segment;
mod source;

pub use data::Data;
pub use error::{Error, Result};
pub use geo::Geo;
pub use producer::Producer;
pub use publisher::Publisher;
pub use regs::Regs;
pub use segment::Segment;
pub use source::Source;
