# Decisions

Choices that deviate from the LunaPinc standards, or that a reader would otherwise question, with
the reason for each.

## Advisory ignores

- **RUSTSEC-2026-0543, chrono unmaintained.** chrono stays an optional backend behind the `chrono`
  feature, because most users, and everyone migrating from chronoutil, still depend on it. The
  README recommends jiff for new code. Review on 2027-06-01, or drop the backend if chrono gets a
  security advisory that won't be fixed.

## MSRV has one source

The 1.0 plan replaced `build.rs`, which rewrote the MSRV markers in `README.md` and `src/lib.rs` on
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
