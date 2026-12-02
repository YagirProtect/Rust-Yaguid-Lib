//! Typed IDs declared with [`uid!`], using atomic counters or optional UUID v4.

/// The UUID type used by ID declarations with the `uuid` feature enabled.
#[cfg(feature = "uuid")]
pub use uuid::Uuid;

/// Declares ID types backed by atomic counters or UUID v4.
///
/// Each declaration selects `u32`, `u64`, or (with the `uuid` feature) `Uuid`
/// as its underlying type. No dependencies are enabled by default.
/// Types are private by default. Add `pub`, `pub(crate)`, `pub(super)`, or
/// `pub(in path)` to select their visibility, just as with a normal struct.
/// Counters start at `1` and are shared by all threads in the current process.
/// Different ID types may contain the same number, but cannot be used
/// interchangeably. The maximum value is issued once; exhausted counters
/// permanently stop issuing IDs. `get_id()` panics on exhaustion, while
/// `try_get_id()` returns `None`.
///
/// ```
/// use yaguid::uid;
///
/// uid!(UserId: u32, MeshId: u32, EntityId: u64);
///
/// let user = UserId::get_id();
/// assert_eq!(user.get(), 1);
/// assert_eq!(UserId::get_id().get(), 2);
/// assert_eq!(MeshId::get_id().get(), 1);
///
/// let entity: u64 = EntityId::get_id().get();
/// assert_eq!(entity, 1);
///
/// let next_user = UserId::try_get_id().unwrap();
/// assert_eq!(next_user.get(), 3);
/// ```
///
/// Mixing ID types is a compile error:
///
/// ```compile_fail
/// use yaguid::uid;
///
/// uid!(UserId: u32, MeshId: u32);
///
/// fn find_user(id: UserId) {}
///
/// find_user(MeshId::get_id());
/// ```
///
/// Visibility can be selected independently for each ID type:
///
/// ```
/// mod ids {
///     yaguid::uid!(pub UserId: u32, pub(crate) EntityId: u64, MeshId: u32);
/// }
///
/// let user = ids::UserId::get_id();
/// let entity = ids::EntityId::get_id();
/// assert_eq!(user.get(), 1);
/// assert_eq!(entity.get(), 1);
/// ```
///
/// Private ID types cannot be accessed from the parent module:
///
/// ```compile_fail
/// mod ids {
///     yaguid::uid!(MeshId: u32);
/// }
///
/// let mesh = ids::MeshId::get_id();
/// ```
///
/// `pub(super)` does not expose the type beyond its parent module:
///
/// ```compile_fail
/// mod ids {
///     pub mod internal {
///         yaguid::uid!(pub(super) MeshId: u32);
///     }
/// }
///
/// let mesh = ids::internal::MeshId::get_id();
/// ```
///
/// Enable the `uuid` Cargo feature to generate UUID v4 IDs. UUID-backed types
/// provide `get_id()` and `get()`, without a counter or `try_get_id()` method.
/// UUID collisions are extremely unlikely, but uniqueness is not guaranteed.
///
/// ```
/// # #[cfg(feature = "uuid")]
/// # {
/// use yaguid::{uid, Uuid};
///
/// uid!(pub SessionId: Uuid, UserId: u32);
///
/// let session = SessionId::get_id();
/// let raw: Uuid = session.get();
/// assert_eq!(raw.get_version_num(), 4);
/// println!("{}", raw);
/// assert_eq!(UserId::get_id().get(), 1);
/// # }
/// ```
#[cfg_attr(
    feature = "uuid",
    doc = r#"
UUID-backed categories remain distinct types:

```compile_fail
use yaguid::uid;

uid!(SessionId: Uuid, AssetId: Uuid);

fn find_session(id: SessionId) {}

find_session(AssetId::get_id());
```
"#
)]
#[cfg_attr(
    not(feature = "uuid"),
    doc = r#"
UUID declarations require the `uuid` Cargo feature:

```compile_fail
yaguid::uid!(SessionId: Uuid);
```
"#
)]
#[macro_export]
macro_rules! uid {
    ($($visibility:vis $name:ident: $value:ident),+ $(,)?) => {
        $($crate::uid!(@declare $visibility $name: $value);)+
    };
    (@declare $visibility:vis $name:ident: u32) => {
        $crate::uid!(@impl $visibility $name, ::core::primitive::u32, ::std::sync::atomic::AtomicU32);
    };
    (@declare $visibility:vis $name:ident: u64) => {
        $crate::uid!(@impl $visibility $name, ::core::primitive::u64, ::std::sync::atomic::AtomicU64);
    };
    (@declare $visibility:vis $name:ident: Uuid) => {
        $crate::__uid_uuid!($visibility $name);
    };
    (@impl $visibility:vis $name:ident, $value:ty, $atomic:ty) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $visibility struct $name($value);

        impl $name {
            /// Returns the next typed ID, starting at `1`.
            ///
            /// # Panics
            ///
            /// Panics when all IDs have been issued.
            pub fn get_id() -> Self {
                Self::try_get_id()
                    .expect(concat!(stringify!($name), " ID counter exhausted"))
            }

            /// Returns the next typed ID, or `None` if all IDs have been issued.
            ///
            /// Once exhausted, the counter permanently stops issuing IDs.
            pub fn try_get_id() -> ::core::option::Option<Self> {
                static NEXT: $atomic = <$atomic>::new(1);

                NEXT.try_update(
                    ::std::sync::atomic::Ordering::Relaxed,
                    ::std::sync::atomic::Ordering::Relaxed,
                    |next| {
                        if next == 0 {
                            ::core::option::Option::None
                        } else {
                            // Zero marks permanent exhaustion after issuing MAX.
                            ::core::option::Option::Some(next.wrapping_add(1))
                        }
                    },
                )
                .ok()
                .map(Self)
            }

            /// Returns the underlying number without advancing the counter.
            pub const fn get(self) -> $value {
                self.0
            }
        }
    };
}

// Select the backend in this crate, rather than checking the caller's features.
#[cfg(feature = "uuid")]
#[doc(hidden)]
#[macro_export]
macro_rules! __uid_uuid {
    ($visibility:vis $name:ident) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $visibility struct $name($crate::Uuid);

        impl $name {
            /// Generates a new typed UUID v4.
            ///
            /// # Panics
            ///
            /// Panics if the random source cannot provide random data.
            pub fn get_id() -> Self {
                Self($crate::Uuid::new_v4())
            }

            /// Returns the underlying UUID without generating a new ID.
            pub const fn get(self) -> $crate::Uuid {
                self.0
            }
        }
    };
}

#[cfg(not(feature = "uuid"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __uid_uuid {
    ($visibility:vis $name:ident) => {
        compile_error!("UUID IDs require enabling the `uuid` feature on the `yaguid` dependency");
    };
}

#[cfg(test)]
mod tests {
    // Exercise the same expansion with u8 so the full ID space can be exhausted.
    #[test]
    fn exhaustion_is_permanent_even_after_a_caught_panic() {
        uid!(@impl SmallId, u8, std::sync::atomic::AtomicU8);

        for expected in 1..u8::MAX {
            assert_eq!(SmallId::get_id().get(), expected);
        }

        assert_eq!(SmallId::try_get_id().unwrap().get(), u8::MAX);
        assert_eq!(SmallId::try_get_id(), None);
        assert_eq!(SmallId::try_get_id(), None);

        let panic = std::panic::catch_unwind(SmallId::get_id).unwrap_err();
        assert_eq!(
            panic.downcast_ref::<String>().unwrap(),
            "SmallId ID counter exhausted"
        );
        assert_eq!(SmallId::try_get_id(), None);
        assert!(std::panic::catch_unwind(SmallId::get_id).is_err());
    }

    #[test]
    fn concurrent_requests_issue_each_remaining_id_once() {
        uid!(@impl SmallId, u8, std::sync::atomic::AtomicU8);

        for expected in 1..=247 {
            assert_eq!(SmallId::get_id().get(), expected);
        }

        let barrier = std::sync::Barrier::new(16);
        let mut ids = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..16)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        SmallId::try_get_id().map(SmallId::get)
                    })
                })
                .collect();

            handles
                .into_iter()
                .filter_map(|handle| handle.join().unwrap())
                .collect::<Vec<_>>()
        });

        ids.sort_unstable();
        assert_eq!(ids, (248..=u8::MAX).collect::<Vec<_>>());
        assert_eq!(SmallId::try_get_id(), None);
    }
}
