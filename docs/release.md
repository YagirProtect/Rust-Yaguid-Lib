# Preparing a release

[Home](../README.md) · [Changelog](../CHANGELOG.md)

## Metadata

The initial release candidate is `0.1.0`, licensed under MIT. The configured
repository is `https://github.com/YagirProtect/Rust-Yaguid-Lib`, following the
companion yaglog/yagmath naming scheme. Confirm this is the intended repository
before publication; the local checkout has no remote configured yet.

Rust 1.95 is the minimum supported version because numeric generators use
`AtomicU32::try_update` and `AtomicU64::try_update`. UUID support is optional;
the default feature set has no external dependencies. docs.rs builds all features.
The crate requires std. Numeric declarations require the corresponding 32-bit
or 64-bit atomic support. UUID generation relies on the platform support of
the `uuid` crate's random source; CI covers desktop Windows and Linux.

## Verify the candidate

```sh
cargo fmt --check
cargo clippy --locked --all-targets --no-default-features -- -D warnings
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo test --locked --release --all-features
cargo +1.95.0 test --locked --no-default-features
cargo +1.95.0 test --locked --all-features
python scripts/check_docs.py
cargo package --locked --list
cargo publish --locked --dry-run --all-features
```

Set `RUSTDOCFLAGS` to `-D warnings` when running
`cargo doc --locked --all-features --no-deps` for the strict documentation check
used in CI. The documentation checker validates local links, package-version
examples, and README Rust blocks against both feature configurations.

For a local tree with uncommitted changes, add `--allow-dirty` to package and
dry-run commands. This includes the working changes in the candidate archive;
review and commit the final tree before actual publication. A dry run does
not upload the package.

## Archive contents

The package allowlist contains Rust sources, tests, release notes, README,
changelog, license, and Cargo metadata. It excludes `target/`, `.idea/`, Git
internals, CI definitions, and maintenance scripts. Python is used only for
repository checks and is not required by the published crate.

Inspect `target/package/yaguid-0.1.0.crate` and `cargo package --list` before
uploading. Keep `Cargo.lock` committed for repeatable repository checks;
consuming projects resolve their own lockfiles. Both default and UUID builds
must pass. The archive's default build is checked by `cargo package`, and the
all-features build by the publication dry run.

## Publish

1. Confirm the configured GitHub URL, add the intended remote, and push the reviewed tree.
2. Confirm stable Windows/Linux and Rust 1.95 CI jobs pass for that commit.
3. Replace the changelog's Unreleased heading with the actual release date.
4. Commit the release notes and repeat candidate verification on the final tree.
5. Authenticate with `cargo login` if needed; keep credentials out of source and logs.
6. Run `cargo publish --locked --dry-run --all-features`, then `cargo publish --locked --all-features`.
7. After the upload succeeds, tag the published commit as `v0.1.0` and push the tag.
8. Check the crates.io package and docs.rs API reference.

The first publication requires an available crate name and account permission
to publish it. A successful dry run does not reserve the name. GitHub Actions
contains validation steps only and does not publish packages or use registry tokens.
