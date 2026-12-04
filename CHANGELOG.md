# Changelog

## 0.2.0 - Unreleased

- Breaking: numeric `get_id()` returns `u32` or `u64` directly; `try_get_id()` returns the corresponding `Option`.
- Breaking: UUID `get_id()` returns `yaguid::Uuid` directly.
- Generated names are generator namespaces; wrapper values and their `.get()` method are removed.
- Starting values, one-time initialization, visibility, exhaustion, and threading behavior are preserved.
- Update consumers from `Generator::get_id().get()` to `Generator::get_id()`;
  replace stored wrapper types with the declared primitive type or `yaguid::Uuid`.

## 0.1.0

Initial release.

- Typed `u32` and `u64` ID generators declared through `uid!`.
- Independent atomic counters shared across threads, starting at `1` by default.
- Constant starting expressions and one-time runtime initialization with `set_start()`.
- Permanent exhaustion with `get_id()` panics and optional `try_get_id()` handling.
- Per-type Rust visibility, `Copy`, `Display`, equality, ordering, and hashing.
- Optional UUID v4 generation and the `yaguid::Uuid` re-export.
- MIT license, English documentation, and concurrent initialization/allocation tests.
