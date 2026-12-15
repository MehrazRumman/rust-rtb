# rust-rtb (OpenRTB 2.5)

[![Crates.io](https://img.shields.io/crates/v/rust-rtb)](https://crates.io/crates/rust-rtb)
[![Downloads](https://img.shields.io/crates/d/rust-rtb)](https://crates.io/crates/rust-rtb)
[![Docs.rs](https://img.shields.io/docsrs/rust-rtb)](https://docs.rs/rust-rtb)
[![CI](https://github.com/MehrazRumman/rust-rtb/actions/workflows/ci.yml/badge.svg)](https://github.com/MehrazRumman/rust-rtb/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

rust-rtb is a Rust implementation of the [OpenRTB 2.5](https://iabtechlab.com/standards/openrtb/) (Real-Time Bidding) specification. It gives you typed structs for every request and response object in the spec, serde attributes that match the wire format, and `validate()` methods that enforce the spec's required fields and value ranges.

It is the Rust counterpart of [gortb](https://github.com/MehrazRumman/gortb) and follows the same validation rules and error messages.

## Features

- Every OpenRTB 2.5 request and response object: `BidRequest`, `Imp`, `Banner`, `Video`, `Audio`, `Native`, `Pmp`, `Deal`, `Site`, `App`, `Device`, `Geo`, `User`, `Content`, `Source`, `Regs`, `BidResponse`, `SeatBid`, `Bid` and the rest
- `Serialize` and `Deserialize` with the spec's JSON keys; unset optional fields are left out
- Every type implements `Default`, so you set only the fields you need
- `validate()` on request and response objects, applied recursively (a `BidRequest` validates its impressions, and each `Imp` validates its banner, video, audio, native, metric and deal objects)
- A single `Error` enum with one variant per rule, context for nested failures, and `root_cause()` to match the rule at any depth
- Multi-format impressions (an `Imp` with more than one media object) are supported
- No unsafe code; depends only on `serde` and `serde_json`

## Installation

```bash
cargo add rust-rtb serde_json
```

or add it to `Cargo.toml` by hand:

```toml
[dependencies]
rust-rtb = "0.1"
serde_json = "1"
```

The library is imported as `rust_rtb`.

## Quick start

### Building and sending a bid request

```rust
use rust_rtb::{Banner, BidRequest, Device, Imp, Site};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let req = BidRequest {
        id: "bid-req-1".into(),
        imp: vec![Imp {
            id: "imp-1".into(),
            banner: Some(Banner { w: 300, h: 250, ..Default::default() }),
            bid_floor: 0.5,
            bid_floor_cur: "USD".into(),
            ..Default::default()
        }],
        site: Some(Site {
            id: "site-1".into(),
            domain: "example.com".into(),
            page: "https://example.com/article".into(),
            ..Default::default()
        }),
        device: Some(Device {
            ua: "Mozilla/5.0".into(),
            ip: "192.0.2.1".into(),
            ..Default::default()
        }),
        t_max: 120,
        cur: vec!["USD".into()],
        ..Default::default()
    };

    req.validate()?;

    let body = serde_json::to_string(&req)?;
    println!("Bid Request: {body}");
    Ok(())
}
```

### Parsing and validating a bid response

```rust,ignore
use rust_rtb::BidResponse;

let resp: BidResponse = serde_json::from_slice(&body)?;
resp.validate()?;

// An empty seat_bids list is a valid no-bid; nbr carries the reason code.
for seat in &resp.seat_bids {
    for bid in &seat.bids {
        println!("{} {} {}", bid.imp_id, bid.price, bid.deal_id);
    }
}
```

### Handling validation errors

Errors in nested objects are wrapped with context, for example `invalid impression: invalid banner: banner must have either w/h or format specified`. `root_cause()` returns the rule that failed, and the wrappers are also exposed through `std::error::Error::source`.

```rust,ignore
use rust_rtb::Error;

if let Err(err) = req.validate() {
    match err.root_cause() {
        Error::MissingId | Error::MissingImp => { /* reject as malformed */ }
        Error::NoMediaPresent => { /* impression offers no banner, video, audio or native */ }
        _ => eprintln!("invalid bid request: {err}"),
    }
}
```

## Validation rules

| Object | Rules enforced |
| --- | --- |
| `BidRequest` | `id` and at least one `imp` are required; exactly one of `site` or `app` must be set; `imp` IDs must be unique; `app` and every `imp` are validated |
| `Imp` | `id` required; at least one of `banner`, `video`, `audio`, `native`; `instl`, `clickbrowser`, `secure` must be 0 or 1; `bidfloor` must be non-negative and carry a `bidfloorcur` when positive; nested media, `metric` and `pmp.deals` are validated |
| `Banner` | `w`/`h` or at least one `format`; `topframe` and `vcm` must be 0 or 1; every `expdir` value must be 1 to 6 |
| `Video` | `mimes` required |
| `Audio` | `mimes` required |
| `Native` | `request` required |
| `Metric` | `type` required |
| `App` | `privacypolicy` and `paid` must be 0 or 1 |
| `Deal` | `id` required |
| `BidResponse` | `id` required; every `seatbid` is validated; no `seatbid` is a valid no-bid |
| `SeatBid` | at least one `bid`, each validated |
| `Bid` | `id`, `impid` required; `price` must be greater than 0 |

Objects not listed above (`Site`, `Device`, `Geo`, `User`, `Content`, and so on) have no required fields in the spec and therefore no `validate()` method.

## Field names

Rust fields use snake_case and are renamed to the spec's keys on the wire, for example `bid_floor_cur` ↔ `bidfloorcur`, `imp_id` ↔ `impid`, `seat_bids` ↔ `seatbid`, `Site::referrer` ↔ `ref`, and `Content::length` ↔ `len`. Fields whose spec name is a Rust keyword are renamed too: `Geo::kind` and `Metric::kind` are `type` on the wire. The doc comment on each field names the spec key where it differs.

## Zero values

As in the spec's wire format, an integer, float, string or list field equal to its zero value is treated as unset and left out of the JSON. Required fields (`id`, `imp`, `mimes`, `request`, `price`, `metric.value`, ...) are always written. Because of this, a field whose spec default is non-zero, such as `video.boxingallowed` (default 1), cannot be sent with an explicit `0`.

## Extensions

Every object has an `ext: Option<serde_json::Value>` field for exchange-specific extensions. Assign any JSON value to it; when parsing, it is filled with whatever JSON the field held. GDPR consent signalling as defined by the IAB's OpenRTB 2.5 GDPR addendum is carried in `Regs::ext` and `User::ext`.

## Minimum supported Rust version

Rust 1.70.

## Documentation

Full API documentation is on [docs.rs](https://docs.rs/rust-rtb). See [CHANGELOG.md](CHANGELOG.md) for release notes.

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines. Run the checks locally with:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.

## Support

If you encounter any issues or have questions, please file an issue on the [GitHub issue tracker](https://github.com/MehrazRumman/rust-rtb/issues).

## Acknowledgments

- The IAB Tech Lab OpenRTB 2.5 specification
