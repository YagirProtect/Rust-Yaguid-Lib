//! Numeric ID generation, formatting, visibility, and threading scenarios.

use yaguid::uid;

#[test]
fn display_formats_stored_numbers_without_allocating_ids() {
    uid!(UserId: u32 = 42, EntityId: u64 = u64::MAX);

    let user = UserId::get_id();
    let entity = EntityId::get_id();

    assert_eq!(user.to_string(), "42");
    assert_eq!(format!("User: {user}"), "User: 42");
    assert_eq!(format!("{user:06}"), "000042");
    assert_eq!(format!("{user:>5}"), "   42");
    assert_eq!(entity.to_string(), "18446744073709551615");
    assert_eq!(user.get(), 42);
    assert_eq!(UserId::get_id().get(), 43);
    assert_eq!(EntityId::try_get_id(), None);
}

mod visibility {
    yaguid::uid!(pub PublicId: u32, pub(crate) CrateId: u64, PrivateId: u32);

    pub mod nested {
        yaguid::uid!(
            pub(super) ParentId: u32,
            pub(in crate::visibility) ScopedId: u64,
        );
    }

    pub fn internal_ids() -> (u32, u32, u64) {
        (
            PrivateId::get_id().get(),
            nested::ParentId::get_id().get(),
            nested::ScopedId::get_id().get(),
        )
    }
}

#[test]
fn visibility_controls_access_across_modules() {
    assert_eq!(visibility::PublicId::get_id().get(), 1);
    assert_eq!(visibility::CrateId::get_id().get(), 1);
    assert_eq!(visibility::internal_ids(), (1, 1, 1));
}

#[test]
fn ids_start_at_one_and_increase() {
    uid!(UserId: u32, EntityId: u64);

    for expected in 1..=100 {
        let user: u32 = UserId::get_id().get();
        let entity: u64 = EntityId::get_id().get();

        assert_eq!(user, expected);
        assert_eq!(entity, u64::from(expected));
    }
}

#[test]
fn categories_have_independent_counters() {
    uid!(UserId: u32, MeshId: u32, EntityId: u64,);

    assert_eq!(UserId::get_id().get(), 1);
    assert_eq!(UserId::get_id().get(), 2);
    assert_eq!(MeshId::get_id().get(), 1);
    assert_eq!(EntityId::get_id().get(), 1);
    assert_eq!(MeshId::get_id().get(), 2);
    assert_eq!(UserId::get_id().get(), 3);
    assert_eq!(EntityId::get_id().get(), 2);
}

#[test]
fn copying_an_id_preserves_its_value() {
    uid!(UserId: u32);

    let original = UserId::get_id();
    let copied = original;

    assert_eq!(original, copied);
    assert_eq!(original.get(), 1);
    assert_eq!(original.get(), 1);
    assert_eq!(UserId::get_id().get(), 2);
}

#[test]
fn separate_macro_calls_can_share_a_scope() {
    uid!(UserId: u32);
    uid!(MeshId: u64);

    assert_eq!(UserId::get_id().get(), 1);
    assert_eq!(MeshId::get_id().get(), 1);
}

#[test]
fn both_methods_share_the_same_counter() {
    uid!(UserId: u32, EntityId: u64);

    assert_eq!(UserId::get_id().get(), 1);
    assert_eq!(UserId::try_get_id().unwrap().get(), 2);
    assert_eq!(UserId::get_id().get(), 3);
    assert_eq!(EntityId::try_get_id().unwrap().get(), 1);
    assert_eq!(EntityId::get_id().get(), 2);
    assert_eq!(EntityId::try_get_id().unwrap().get(), 3);
}

#[test]
fn concurrent_requests_produce_unique_ids() {
    uid!(UserId: u32, EntityId: u64);

    let barrier = std::sync::Barrier::new(8);
    let (mut users, mut entities) = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    barrier.wait();
                    (0..512)
                        .map(|index| {
                            if index % 2 == 0 {
                                (UserId::get_id().get(), EntityId::get_id().get())
                            } else {
                                (
                                    UserId::try_get_id().unwrap().get(),
                                    EntityId::try_get_id().unwrap().get(),
                                )
                            }
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();

        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap())
            .unzip::<_, _, Vec<_>, Vec<_>>()
    });

    users.sort_unstable();
    entities.sort_unstable();
    assert_eq!(users, (1..=4096).collect::<Vec<u32>>());
    assert_eq!(entities, (1..=4096).collect::<Vec<u64>>());
}

#[test]
fn typed_ids_can_be_shared_and_returned_across_threads() {
    uid!(UserId: u32, EntityId: u64);

    let original_user = UserId::get_id();
    let original_entity = EntityId::get_id();
    let barrier = std::sync::Barrier::new(8);

    let (mut users, mut entities) = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                // Shared references require Sync; returning typed IDs requires Send.
                let user = &original_user;
                let entity = &original_entity;
                let barrier = &barrier;

                scope.spawn(move || {
                    barrier.wait();
                    assert_eq!(user.get(), 1);
                    assert_eq!(entity.get(), 1);

                    (UserId::get_id(), EntityId::try_get_id().unwrap())
                })
            })
            .collect();

        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .unzip::<_, _, Vec<_>, Vec<_>>()
    });

    users.sort_unstable();
    entities.sort_unstable();
    assert_eq!(
        users.into_iter().map(UserId::get).collect::<Vec<_>>(),
        (2..=9).collect::<Vec<_>>()
    );
    assert_eq!(
        entities.into_iter().map(EntityId::get).collect::<Vec<_>>(),
        (2..=9).collect::<Vec<_>>()
    );
    assert_eq!(original_user.get(), 1);
    assert_eq!(original_entity.get(), 1);
    assert_eq!(UserId::get_id().get(), 10);
    assert_eq!(EntityId::get_id().get(), 10);
}
