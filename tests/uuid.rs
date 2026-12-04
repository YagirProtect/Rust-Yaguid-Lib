//! Optional UUID direct return types, generation, and threading scenarios.

#![cfg(feature = "uuid")]

use yaguid::{Uuid, uid};

mod ids {
    yaguid::uid!(pub SessionId: Uuid, pub(crate) AssetId: Uuid);
}

#[test]
fn generates_uuid_v4_without_importing_the_dependency() {
    let raw: Uuid = ids::SessionId::get_id();

    assert_eq!(raw.get_version_num(), 4);
    assert_eq!(raw.as_bytes()[8] & 0xc0, 0x80);
    assert!(!raw.is_nil());
    assert_ne!(raw, ids::SessionId::get_id());
    assert_eq!(ids::AssetId::get_id().get_version_num(), 4);
}

#[test]
fn uuid_and_numeric_types_can_share_a_declaration() {
    uid!(SessionId: Uuid, UserId: u32, EntityId: u64);

    assert_eq!(UserId::get_id(), 1);
    assert_eq!(SessionId::get_id().get_version_num(), 4);
    assert_eq!(EntityId::get_id(), 1);
    assert_eq!(UserId::get_id(), 2);
}

#[test]
fn uuid_generators_return_raw_values_across_threads() {
    uid!(SessionId: Uuid, AssetId: Uuid);

    let original = SessionId::get_id();
    let barrier = std::sync::Barrier::new(8);

    let generated = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let barrier = &barrier;

                scope.spawn(move || {
                    barrier.wait();

                    (0..512)
                        .map(|_| (SessionId::get_id(), AssetId::get_id()))
                        .collect::<Vec<_>>()
                })
            })
            .collect();

        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap())
            .collect::<Vec<_>>()
    });

    assert_eq!(generated.len(), 4096);

    let mut seen = std::collections::HashSet::new();
    seen.insert(original);

    for (session, asset) in generated {
        for raw in [session, asset] {
            assert_eq!(raw.get_version_num(), 4);
            assert_eq!(raw.as_bytes()[8] & 0xc0, 0x80);
            // Check this sample for duplicates; UUID uniqueness is probabilistic.
            assert!(
                seen.insert(raw),
                "Duplicate UUID in concurrent sample: {raw}"
            );
        }
    }

    assert_eq!(seen.len(), 8193);
}
