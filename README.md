# yaguid

Typed Rust IDs with **independent atomic counters, explicit numeric types,
optional UUID v4 generation, and per-type visibility**. Declare your ID types
with `uid!`, then call `UserId::get_id()`. No generator instance is required.
No external dependencies are enabled by default.

[Usage](#usage) · [API map](#api-map) · [ID behavior](#behavior) · [Validation](#validation)

## Usage

After the first release is published on crates.io, add this to your `Cargo.toml`:

```toml
[dependencies]
yaguid = "0.1.0"
```

Then use it in your Rust code:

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

    println!("User: {}", user.get());           // 1
    println!("Next user: {}", next_user.get()); // 2
    println!("Mesh: {}", mesh.get());           // 1
    println!("Entity: {}", entity.get());       // 1
}
```

Each declared type has its own counter starting at `1`. `get_id()` returns a
typed value; `.get()` extracts its stored number without advancing the counter.

## Documentation

### Cargo features

| Use case | Features to request | External dependencies |
|---|---|---|
| Numeric IDs using `u32` or `u64` | None | None |
| Numeric IDs and UUID v4 IDs | `["uuid"]` | `uuid` and its random source dependencies |

For UUID support, enable the optional feature:

```toml
[dependencies]
yaguid = { version = "0.1.0", features = ["uuid"] }
```

| You need… | Read |
|---|---|
| Storage types, methods and return values | [API map](#api-map) |
| Counter limits, threads and uniqueness | [Behavior](#behavior) |
| Public, crate-local or private ID types | [Visibility](#visibility) |
| Explicit handling of counter exhaustion | [Exhaustion handling](#exhaustion-handling) |
| IDs generated across runs and machines | [UUID](#uuid) |

## API map

| Declaration | Stored value | Generation |
|---|---|---|
| `UserId: u32` | `u32` | Independent atomic counter |
| `EntityId: u64` | `u64` | Independent atomic counter |
| `SessionId: Uuid` | `yaguid::Uuid` | Random UUID v4; requires `uuid` |

| Method | Numeric ID types | UUID ID types |
|---|---|---|
| `Type::get_id()` | `Self`; panics on exhaustion | `Self`; generates UUID v4 |
| `Type::try_get_id()` | `Option<Self>`; `None` on exhaustion | Not available |
| `id.get()` | Stored `u32` or `u64` | Stored `yaguid::Uuid` |

All generated types implement `Copy`, `Clone`, `Debug`, `PartialEq`, `Eq`,
`PartialOrd`, `Ord`, and `Hash`. Pass IDs by value or use them as keys in
`HashMap` and `BTreeMap`.

Distinct ID types cannot be used interchangeably, even when they have the same
storage type. This example does not compile:

```compile_fail
use yaguid::uid;

uid!(UserId: u32, MeshId: u32);

fn find_user(id: UserId) {}

find_user(MeshId::get_id());
```

## Behavior

- Numeric counters issue **`1..=MAX`** for the selected integer type.
- Each declared type has an independent counter. Different ID types can contain
  the same number.
- All threads using the same declared type share its counter. Allocation is
  atomic; execution order across threads may vary, but IDs will not repeat.
- `get_id()` and `try_get_id()` allocate from the same counter. Calling `.get()`
  only reads the stored value.
- **Exhaustion is permanent.** Counters never wrap around or reuse issued IDs.
  `get_id()` panics; `try_get_id()` returns `None`.
- Numeric counters live in memory and restart with each process. Their
  uniqueness does not extend across runs or machines.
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

assert_eq!(user.get(), 1);
assert_eq!(entity.get(), 1);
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

## Exhaustion handling

For normal use, call `UserId::get_id()`. If no IDs remain, it panics with
`UserId ID counter exhausted`.

Use `try_get_id()` when exhaustion needs explicit handling:

```rust
use yaguid::uid;

uid!(UserId: u32);

match UserId::try_get_id() {
    Some(id) => println!("{}", id.get()),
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

let session = SessionId::get_id();
let raw = session.get();

// raw is a yaguid::Uuid, re-exported from the uuid crate.
assert_eq!(raw.get_version_num(), 4);
println!("{raw}");

assert_eq!(UserId::get_id().get(), 1);
```

`SessionId` remains a distinct type implementing `Copy`. It stores a UUID value
rather than a string. `.get()` returns the stored UUID without generating
another one. No direct dependency on `uuid` is needed: the underlying type is
available as `yaguid::Uuid`.

UUID types have no counter or exhaustion state, so they provide `get_id()` and
`get()` without `try_get_id()`.

## Validation

```sh
cargo fmt --check
cargo test --no-default-features
cargo test --all-features
cargo doc --all-features --no-deps
```

Tested with Rust 1.99.1. Tests cover numeric sequences, independent counters,
visibility, copying IDs, permanent exhaustion, concurrent allocation, and UUID
v4 generation. Rustdoc examples also check that distinct ID types cannot be
mixed and private types remain inaccessible outside their permitted scope.
