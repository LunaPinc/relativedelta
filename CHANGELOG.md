# Changelog

All notable changes to this crate. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/). Upgrading from 0.3: see the
[migration guide](docs/migrating-to-0.4.md).

## [Unreleased]

## [0.4.1](https://github.com/LunaPinc/relativedelta/compare/v0.4.0...v0.4.1) - 2027-01-01

### Fixed

- Keep the instant of a repeated local time

### Other

- Publish only from the release environment
- Sync with LunaPinc/standards
- Wrap the line on the release key
- Keep the release app's key in an environment
- Require the owner's review of workflows and agent instructions
- Cover the skipped hour and move the chrono zone tests
- Say when the local time is unchanged
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Enable clippy pedantic in Cargo.toml
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Sync with LunaPinc/standards
- Comment on pull requests only when coverage changes
- Merge pull request #26 from LunaPinc/refactor/chrono-ops
- Exercise every operator form in the backend suite
- *(chrono)* Generate the operators with impl_op_ex
- Say which backends use the calendar module
- Sync with LunaPinc/standards
- Merge pull request #22 from LunaPinc/chore/standards-sync
- *(deps)* Raise dev-dependency minimums to versions the tests build with
- Sync with LunaPinc/standards
- *(deps)* Bump taiki-e/install-action from 2.90.8 to 2.90.11
- Upload coverage to Codecov with OIDC

### Fixed

- Adding a rule to a `chrono::DateTime<Tz>` or `jiff::ZonedDateTime` in the hour that repeats when
  the clocks go back no longer fails when the rule leaves the local time unchanged before its
  duration is added, such as one hour, one day or the next Monday. `checked_add` returned `None` and
  `+` panicked.

## [0.4.0](https://github.com/LunaPinc/relativedelta/compare/v0.3.4...v0.4.0) - 2026-11-30

The repository moved to [LunaPinc/relativedelta](https://github.com/LunaPinc/relativedelta).

### Added

- A `jiff` backend for `civil::Date`, `civil::DateTime`, `Timestamp` and `ZonedDateTime`.
- `time::Date` support in the `time` backend.
- `RelativeDelta::checked_add`, generic over every supported type through the sealed `Shift`
  trait, so the same code works with any backend.
- `NthWeekday`, the nth occurrence of a weekday, built with `Weekday::nth` or from a plain
  `Weekday`.
- `Builder::try_build` and its `#[non_exhaustive]` error, `BuildError`, whose `Overflow` variant
  names the relative field as a `Field`.
- `checked_sub`, `checked_neg`, `checked_mul`, `checked_div` and `checked_total_months`, which
  return `None` where the operators and `total_months` panic; `checked_add` also adds two rules.
- `Eq` and `Hash` for `RelativeDelta`; `PartialEq`, `Eq`, `Hash` and `Copy` for `Builder`.
- `TryFrom<u8> for Weekday` with the error `InvalidWeekday`, and `From` for `chrono::Weekday`,
  `time::Weekday` and `jiff::civil::Weekday`.
- A documented [MSRV policy](README.md#msrv-policy), and guides for
  [migrating from 0.3](docs/migrating-to-0.4.md) and
  [coming from chronoutil](docs/from-chronoutil.md).

### Changed

- Backend features name the backend's major version: `chrono-04`, `time-03` and `jiff-1`.
- Absolute setters take `impl Into<Option<T>>`, so `and_day(1)` reads as it should; `Some(..)`
  still compiles. They are no longer `const fn`.
- The weekday is an `NthWeekday` instead of a `(Weekday, i64)` pair, and `with_weekday` takes one
  argument like `and_weekday`. It still serializes as `[weekday, n]`.
- Deserializing an invalid rule, such as `month: 13`, returns an error instead of panicking.
- `a + b` combines absolute fields and the weekday like dateutil: the right operand wins where
  both are set. `a - b` prefers the left operand. Both used to drop them.
- Multiplying a rule keeps its weekday. A fraction of a month left over by multiplying is dropped,
  and the nanoseconds are rounded to the nearest instead of truncated, so `with_days(1) * 0.3` is
  7h12m rather than 7h11m59.999999999s.
- A weekday jump counts the date itself as the first occurrence, in both directions, and treats an
  `nth` of 0 as 1, as dateutil does.
- `+`, `-`, negation, `*`, `/` and `total_months` panic with a message naming the field when an
  `i64` field overflows, in every build; they used to wrap in release builds. Each has a
  `checked_*` form that returns `None` instead.
- The `schemars` feature turns on `serde`.
- The licence is `MPL-2.0` (was `MPL-2.0+`).

### Removed

- `months_f`, its getter and `Builder::and_months_f`. It was never applied to a date.
- `checked_add_date`, `checked_add_naive_datetime`, `checked_add_datetime`,
  `checked_add_primitive_datetime`, `checked_add_offset_datetime` and `checked_add_utc_datetime`,
  replaced by `checked_add`.
- `TryFrom<RelativeDelta>` for `chrono::NaiveDateTime` and `time::PrimitiveDateTime`.
- The public `num_days_in_month`, whose result depended on the enabled backends.
- `Div<usize>` and `Div<f32>`; divide by an `f64`.
- `ysmsdshsmsssns_f`, `yysmmsdds`, `hhsmmssss`, `Builder::and_yysmmsdds`,
  `Builder::and_hhsmmssss` and the deprecated `Builder::new`.
- `From<u8> for Weekday`, which wrapped numbers above 6, and `num_traits::FromPrimitive for
  Weekday`.
- `Deserialize` for `Builder`.
- The `paste` dependency.

### Fixed

- Adding a rule to a `time::OffsetDateTime` kept the wall-clock time but moved it to UTC; it now
  keeps the original offset.
- The `checked_add_*` methods on chrono and time types panicked when years, months or durations
  overflowed; `checked_add` returns `None`.
- The crate builds without `std` with every backend, which a feature-unification bug broke.

## [0.3.4] - 2026-10-21

- Allow `std` APIs when the `std` feature is on.

## [0.3.3] - 2026-10-21

- `checked_add_*` methods that return `None` instead of panicking.
- `no_std` support, with `serde` turning on `std`.

## [0.3.2] - 2026-04-14

- JSON schema generation behind the `schemars` feature.

## [0.3.1] - 2026-04-09

- Support for chrono's `NaiveDate` and `NaiveDateTime`.
- MSRV raised to 1.88.

## [0.3.0] - 2025-08-06

Added the `time` backend and put chrono behind the `chrono` feature, replaced `Builder::new` with
`build`, renamed the `serde1` feature to `serde`, and moved to edition 2024.

## [0.2.2] - 2020-08-27

- Documentation and a weekday example.

## [0.2.1] - 2020-08-22

- Absolute fields on the builder are `Option`s, so they can be cleared.
- Fixed serializing `months_f`.

## [0.2.0] - 2020-08-21

- All fields are private, and the `serde` feature is named `serde1`.

## [0.1.0] - 2020-08-20

The first release.

[0.3.4]: https://github.com/LunaPinc/relativedelta/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/LunaPinc/relativedelta/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/LunaPinc/relativedelta/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/LunaPinc/relativedelta/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/LunaPinc/relativedelta/compare/v0.2.2...v0.3.0
[0.2.2]: https://github.com/LunaPinc/relativedelta/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/LunaPinc/relativedelta/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/LunaPinc/relativedelta/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/LunaPinc/relativedelta/releases/tag/v0.1.0
