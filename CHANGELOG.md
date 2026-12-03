# Changelog

## 0.1.0 - Unreleased

Initial release candidate.

- Typed `u32` and `u64` ID generators declared through `uid!`.
- Independent atomic counters shared across threads, starting at `1` by default.
- Constant starting expressions and one-time runtime initialization with `set_start()`.
- Permanent exhaustion with `get_id()` panics and optional `try_get_id()` handling.
- Per-type Rust visibility, `Copy`, `Display`, equality, ordering, and hashing.
- Optional UUID v4 generation and the `yaguid::Uuid` re-export.
- MIT license, English documentation, and concurrent initialization/allocation tests.
