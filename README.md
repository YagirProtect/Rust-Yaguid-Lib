# yaguid

[![Rust CI](https://github.com/YagirProtect/Rust-Yaguid-Lib/actions/workflows/rust.yml/badge.svg)](https://github.com/YagirProtect/Rust-Yaguid-Lib/actions/workflows/rust.yml)

Rust ID generators with **independent atomic counters, configurable starting values,
optional UUID v4 generation, and per-generator visibility**. Declare your generators
with `uid!`, then call `UserId::get_id()`. No generator instance is required.
No external dependencies are enabled by default.

[Usage](#usage) · [API map](#api-map) · [ID behavior](#behavior) · [Validation](#validation)

## Usage

After version 0.2.0 is published on crates.io, add this to your `Cargo.toml`:

```toml
[dependencies]
yaguid = "0.2.0"
```

Requires Rust 1.95 or later. Licensed under MIT. Then use it in your Rust code:

```rust
use yaguid::uid;

uid!(
    pub UserId: u32,
    MeshId: u32,
    EntityId: u64,
);

fn main() {
    let user = UserId::get_id();
    let next_user = UserId::get_id();
    let mesh = MeshId::get_id();
    let entity = EntityId::get_id();

    println!("User: {user}");           // 1
    println!("Next user: {next_user}"); // 2
    println!("Mesh: {mesh}");           // 1
    println!("Entity: {entity}");       // 1
}
```

Each declared generator has its own counter starting at `1` by default.
`get_id()` returns the selected `u32`, `u64`, or UUID directly.

## Documentation

### Cargo features

| Use case | Features to request | External dependencies |
|---|---|---|
| Numeric IDs using `u32` or `u64` | None | None |
| Numeric IDs and UUID v4 IDs | `["uuid"]` | `uuid` and its random source dependencies |

For UUID support, enable the optional feature:

```toml
[dependencies]
yaguid = { version = "0.2.0", features = ["uuid"] }
```

| You need… | Read |
|---|---|
| Storage types, methods and return values | [API map](#api-map) |
| Counter limits, threads and uniqueness | [Behavior](#behavior) |
| Public, crate-local or private ID types | [Visibility](#visibility) |
| Reserved ID ranges or resuming after loading saved data | [Starting values](#starting-values) |
| Explicit handling of counter exhaustion | [Exhaustion handling](#exhaustion-handling) |
| IDs generated across runs and machines | [UUID](#uuid) |
| Package verification and publishing | [Release guide](https://github.com/YagirProtect/Rust-Yaguid-Lib/blob/master/docs/release.md) |

## API map

| Declaration | Return type | Generation |
|---|---|---|
| `UserId: u32` | `u32` | Independent atomic counter |
| `EntityId: u64` | `u64` | Independent atomic counter |
| `SessionId: Uuid` | `yaguid::Uuid` | Random UUID v4; requires `uuid` |

| Method | Numeric generators | UUID generators |
|---|---|---|
| `Type::get_id()` | `u32` or `u64`; panics on exhaustion | `yaguid::Uuid`; generates UUID v4 |
| `Type::try_get_id()` | `Option<u32>` or `Option<u64>`; `None` on exhaustion | Not available |
| `Type::set_start(start)` | `Result<(), SetStartError>`; configures the first ID once | Not available |

The declared names are namespaces for generation methods. Returned numbers
and UUIDs use their standard `Copy`, `Display`, comparison, and hashing behavior.
They work directly with existing fields and functions:

```rust
use yaguid::uid;

uid!(UserId: u32, MeshId: u32, DocUid: u64);

struct Document {
    id: u64,
}

let document = Document { id: DocUid::get_id() };
let user: u32 = UserId::get_id();
let mesh: u32 = MeshId::get_id();

assert_eq!(document.id, 1);
assert_eq!(user, mesh); // Independent generators can return the same number.
println!("Document: {}", document.id);
```

### Migrating from 0.1

Replace `DocUid::get_id().get()` with `DocUid::get_id()` and
`DocUid::try_get_id().map(DocUid::get)` with `DocUid::try_get_id()`.
Fields that stored the generated wrapper type must use its numeric type or
`yaguid::Uuid`. Generator declarations and `set_start()` calls stay the same.
Values from generators with the same return type can be used interchangeably.

## Behavior

- Numeric counters issue **`START..=MAX`** for the selected integer type.
  The default start is `1`.
- Each declared type has an independent counter. Different ID types can contain
  the same number.
- All threads using the same declared type share its counter. Allocation is
  atomic; execution order across threads may vary, but IDs will not repeat.
- `get_id()` and `try_get_id()` allocate from the same counter and return
  ordinary numeric values directly.
- `set_start()` succeeds once, before the first call to either allocation
  method. Concurrent initialization is serialized; the winning initializer
  selects one sequence for all threads. Zero is reserved for exhaustion.
- **Exhaustion is permanent.** Counters never wrap around or reuse issued IDs.
  `get_id()` panics; `try_get_id()` returns `None`.
- Numeric counters live in memory and restart with each process. When restoring
  saved objects, configure the next unused ID before starting workers. The
  caller must choose a start that does not collide with existing objects.
- UUID v4 IDs use random generation. Collisions are extremely unlikely, but
  uniqueness is not strictly guaranteed. Generation may panic if the random
  source is unavailable.

## Visibility

Visibility follows Rust's usual rules and is selected separately for each type:

```rust
mod ids {
    yaguid::uid!(
        pub UserId: u32,
        pub(crate) EntityId: u64,
        MeshId: u32,
    );
}

let user = ids::UserId::get_id();
let entity = ids::EntityId::get_id();

assert_eq!(user, 1);
assert_eq!(entity, 1);
```

| Modifier | Where the type is accessible |
|---|---|
| None | Its module and descendant modules |
| `pub` | Anywhere the path to the type is accessible |
| `pub(crate)` | Within the current crate |
| `pub(super)` | Its parent module and that module's descendants |
| `pub(in path)` | The specified ancestor module and its descendants |

To expose a type to other crates, provide a public path through public modules
or a `pub use` re-export.

## Starting values

### Constant defaults

Use `= expression` to choose the first numeric ID. The expression must be
evaluated at compile time and produce a nonzero value of the declared type:

```rust
use yaguid::uid;

const LAST_RESERVED_ID: u32 = 999;

uid!(
    UserId: u32 = LAST_RESERVED_ID + 1,
    EntityId: u64 = 1_u64 << 40,
    MeshId: u32,
);

assert_eq!(UserId::get_id(), 1000);
assert_eq!(EntityId::get_id(), 1_u64 << 40);
assert_eq!(MeshId::get_id(), 1);
```

An omitted start defaults to `1`. Zero, out-of-range values, and expressions
that depend on local runtime variables are compile errors.

### Runtime initialization

For a value loaded from a file or database, call `set_start()` before the first
ID request. It overrides the declaration's default without allocating an ID:

```rust
use yaguid::{SetStartError, uid};

uid!(UserId: u32 = 1000);

// Replace this value with the highest ID loaded from saved objects.
let last_saved_id = 5000_u32;
let next_id = last_saved_id.checked_add(1).expect("ID space exhausted");

UserId::set_start(next_id).unwrap();
assert_eq!(UserId::get_id(), 5001);
assert_eq!(UserId::get_id(), 5002);
assert_eq!(UserId::set_start(1), Err(SetStartError::AlreadyInitialized));
```

| Error | Meaning |
|---|---|
| `SetStartError::ZeroStart` | Zero was supplied; the call leaves the counter unchanged |
| `SetStartError::AlreadyInitialized` | A valid start was already set, or either allocation method was called |

`SetStartError` implements `std::error::Error`, so callers can propagate
initialization failures with `?`. An invalid zero start does
not consume the initialization opportunity. Even an exhausted counter cannot
be reinitialized. If the last saved ID is already `MAX`, no further numeric
IDs are available; use `checked_add()` when calculating the next start.

Starting values and `set_start()` apply only to numeric ID types. UUID types
do not accept a starting value.

## Exhaustion handling

For normal use, call `UserId::get_id()`. If no IDs remain, it panics with
`UserId ID counter exhausted`.

Use `try_get_id()` when exhaustion needs explicit handling:

```rust
use yaguid::uid;

uid!(UserId: u32);

match UserId::try_get_id() {
    Some(id) => println!("{}", id),
    None => println!("No IDs remaining"),
}
```

For `u32`, the last ID is `4_294_967_295`. Choose `u64` when a larger ID space
is needed. Both types permanently stop issuing IDs once exhausted.

## UUID

Requires the `uuid` feature. Declare UUID IDs alongside numeric IDs:

```rust
use yaguid::uid;

uid!(
    pub SessionId: Uuid,
    UserId: u32,
);

let session: yaguid::Uuid = SessionId::get_id();

assert_eq!(session.get_version_num(), 4);
println!("Session: {session}");

assert_eq!(UserId::get_id(), 1);
```

`SessionId::get_id()` returns `yaguid::Uuid` directly. It is a UUID value
rather than a string, and implements `Copy` and `Display`. No direct dependency
on `uuid` is needed: the library re-exports its type as `yaguid::Uuid`.

UUID generators have no counter or exhaustion state, so they provide only
`get_id()`, without `try_get_id()` or `set_start()`.

## Validation

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo test --locked --release --all-features
cargo doc --locked --all-features --no-deps
python scripts/check_docs.py
```

CI is configured for Windows/Linux and Rust 1.95. Tests cover numeric sequences, independent counters,
visibility, direct return types, permanent exhaustion, concurrent allocation, and UUID
v4 generation. Initialization tests cover constant and runtime starts, zero
rejection, maximum starts, and competing initializers and allocators.
Rustdoc examples also check direct use in consumer fields and functions,
and that private generators remain inaccessible outside their permitted scope.

See the [release guide](https://github.com/YagirProtect/Rust-Yaguid-Lib/blob/master/docs/release.md)
for archive checks, minimum-version validation, and publication steps.

## License

[MIT License](https://github.com/YagirProtect/Rust-Yaguid-Lib/blob/master/LICENSE).
See the [changelog](https://github.com/YagirProtect/Rust-Yaguid-Lib/blob/master/CHANGELOG.md)
for release notes. Version 0.2.0 is prepared as the next release candidate.
