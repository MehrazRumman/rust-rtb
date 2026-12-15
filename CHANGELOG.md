# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-16

### Added

- Rust types for every OpenRTB 2.5 bid request and bid response object, with
  serde attributes matching the specification's JSON keys. Unset optional
  fields are omitted when serializing.
- `validate()` on `BidRequest`, `Imp`, `Banner`, `Video`, `Audio`, `Native`,
  `Metric`, `App`, `Deal`, `BidResponse`, `SeatBid` and `Bid`, with the same
  rules as gortb 1.2.0. Nested objects are validated recursively.
- `Error` enum with one variant per rule and context variants for nested
  failures; `Error::root_cause()` returns the rule that failed.
- Round-trip and wire-format tests covering every object.

[Unreleased]: https://github.com/MehrazRumman/rust-rtb/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/MehrazRumman/rust-rtb/releases/tag/v0.1.0
