//! Numeric ID generation, direct return types, visibility, and threading scenarios.

use yaguid::uid;

#[test]
fn returns_numbers_directly_to_consumer_fields() {
    uid!(UserId: u32 = 42, EntityId: u64 = u64::MAX);

    struct Document {
        user_id: u32,
        entity_id: u64,
    }

    let document = Document {
        user_id: UserId::get_id(),
        entity_id: EntityId::get_id(),
    };
    let next: Option<u32> = UserId::try_get_id();

    assert_eq!(document.user_id, 42);
    assert_eq!(document.entity_id, u64::MAX);
    assert_eq!(next, Some(43));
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
            PrivateId::get_id(),
            nested::ParentId::get_id(),
            nested::ScopedId::get_id(),
        )
    }
}

#[test]
fn visibility_controls_access_across_modules() {
    assert_eq!(visibility::PublicId::get_id(), 1);
    assert_eq!(visibility::CrateId::get_id(), 1);
    assert_eq!(visibility::internal_ids(), (1, 1, 1));
}

#[test]
fn ids_start_at_one_and_increase() {
    uid!(UserId: u32, EntityId: u64);

    for expected in 1..=100 {
        let user: u32 = UserId::get_id();
        let entity: u64 = EntityId::get_id();

        assert_eq!(user, expected);
        assert_eq!(entity, u64::from(expected));
    }
}

#[test]
fn categories_have_independent_counters() {
    uid!(UserId: u32, MeshId: u32, EntityId: u64,);

    assert_eq!(UserId::get_id(), 1);
    assert_eq!(UserId::get_id(), 2);
    assert_eq!(MeshId::get_id(), 1);
    assert_eq!(EntityId::get_id(), 1);
    assert_eq!(MeshId::get_id(), 2);
    assert_eq!(UserId::get_id(), 3);
    assert_eq!(EntityId::get_id(), 2);
}

#[test]
fn separate_macro_calls_can_share_a_scope() {
    uid!(UserId: u32);
    uid!(MeshId: u64);

    assert_eq!(UserId::get_id(), 1);
    assert_eq!(MeshId::get_id(), 1);
}

#[test]
fn both_methods_share_the_same_counter() {
    uid!(UserId: u32, EntityId: u64);

    assert_eq!(UserId::get_id(), 1);
    assert_eq!(UserId::try_get_id().unwrap(), 2);
    assert_eq!(UserId::get_id(), 3);
    assert_eq!(EntityId::try_get_id().unwrap(), 1);
    assert_eq!(EntityId::get_id(), 2);
    assert_eq!(EntityId::try_get_id().unwrap(), 3);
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
                                (UserId::get_id(), EntityId::get_id())
                            } else {
                                (
                                    UserId::try_get_id().unwrap(),
                                    EntityId::try_get_id().unwrap(),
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
