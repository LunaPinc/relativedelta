# Decisions

Choices that deviate from the LunaPinc standards, or that a reader would otherwise question, with
the reason for each.

## Advisory ignores

- **RUSTSEC-2026-0543, chrono unmaintained.** chrono stays an optional backend behind the `chrono`
  feature, because most users, and everyone migrating from chronoutil, still depend on it. The
  README recommends jiff for new code. Review on 2027-06-01, or drop the backend if chrono gets a
  security advisory that won't be fixed.

## MSRV has one source

The pre-release plan replaced `build.rs`, which rewrote the MSRV markers in `README.md` and `src/lib.rs` on
every build, with a CI check that the markers match `rust-version`. The markers are gone instead:
the README and crate docs point at `rust-version` in `Cargo.toml`, which crates.io and docs.rs show,
so there is nothing to keep in sync and nothing to check. `scripts/msrv.sh` tests that version.

## Absolute setters are not `const`

`with_day`, `and_day` and the other setters of absolute fields take `impl Into<Option<T>>`, so
`and_day(1)` and `and_day(None)` both read naturally. `Into::into` cannot be called in a `const fn`
on stable Rust, so those setters lost `const`. The setters of relative fields keep it.

## Releases through release-plz

Releases follow release-plz's documented workflow, as the `rust-lib` pack asks of a crate on
crates.io. The workflow uses two actions, both widely used, maintained and released this month:
`release-plz/action` (Apache-2.0), which installs release-plz and publishes through crates.io
trusted publishing, and `actions/create-github-app-token` (MIT), which mints a token for the
`lunapinc-ci-release` app so the release PR triggers the required `checks`. Only the release PR
job gets the app token. The release job tags and creates the GitHub release with `GITHUB_TOKEN`, because nothing
needs to react to those tags. `release_always = false` makes a merged release PR the only trigger,
and that merge is the approval to publish.

## Multiplying a rule carries fractions down, unlike dateutil

dateutil's `relativedelta * f` truncates each field on its own, so `relativedelta(years=1) * 0.5`
is empty. This crate carries the fraction of a year into months, and the fraction of a day into
hours, minutes, seconds and nanoseconds, so `with_years(1) * 0.5` is six months, as it was in 0.3;
code built on 0.3 relies on it. A fraction of a month is dropped, because a month has no fixed
number of days to carry it into. 0.3 kept it in `months_f`, which no backend ever applied, so
dropping it changes no date. Division multiplies by the reciprocal, as in dateutil.

## The jiff feature is `jiff-1`

The backend features name the backend's major version, so that a new major version arrives as a
new feature instead of a breaking change. The pre-release plan named the jiff feature `jiff-02`, on the
belief that jiff was at 0.2; jiff is at 1.x, so the feature is `jiff-1`, with `chrono-04` and
`time-03` beside it.

## The serialized shape has its own type

`RelativeDelta` serializes through a private `Fields` struct (`serde(into, try_from)`), so that
deserializing validates through `Builder::try_build` and returns its error instead of panicking,
and `Builder` needs no public `Deserialize`. The struct repeats the field list once more; in
return, the shape users store is defined in one place, apart from the type's layout.

## `schemars` turns on `serde`

The JSON schema is derived from the `serde` attributes, and the serialized shape is the private
`Fields` struct, which exists only with `serde`. Without it, schemars would describe the type's
layout instead: every relative field required and the weekday as an object, which matches no JSON
this crate writes. schemars depends on serde already, so the feature adds no crate.
