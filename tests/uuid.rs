//! Optional UUID generation, formatting, copying, and threading scenarios.

#![cfg(feature = "uuid")]

use yaguid::{Uuid, uid};

mod ids {
    yaguid::uid!(pub SessionId: Uuid, pub(crate) AssetId: Uuid);
}

#[test]
fn display_formats_the_stored_uuid() {
    uid!(SessionId: Uuid);

    let session = SessionId::get_id();
    let raw = session.get();
    let text = session.to_string();

    assert_eq!(text, raw.to_string());
    assert_eq!(text.len(), 36);
    assert_eq!(Uuid::try_parse(&text).unwrap(), raw);
    assert_eq!(format!("Session: {session}"), format!("Session: {raw}"));
    assert_eq!(session.get(), raw);
}

#[test]
fn generates_uuid_v4_without_importing_the_dependency() {
    let session = ids::SessionId::get_id();
    let raw: Uuid = session.get();

    assert_eq!(raw.get_version_num(), 4);
    assert_eq!(raw.as_bytes()[8] & 0xc0, 0x80);
    assert!(!raw.is_nil());
    assert_ne!(session, ids::SessionId::get_id());
    assert_eq!(ids::AssetId::get_id().get().get_version_num(), 4);
}

#[test]
fn uuid_and_numeric_types_can_share_a_declaration() {
    uid!(SessionId: Uuid, UserId: u32, EntityId: u64);

    assert_eq!(UserId::get_id().get(), 1);
    assert_eq!(SessionId::get_id().get().get_version_num(), 4);
    assert_eq!(EntityId::get_id().get(), 1);
    assert_eq!(UserId::get_id().get(), 2);
}

#[test]
fn copying_a_uuid_id_preserves_its_value() {
    uid!(SessionId: Uuid);

    let original = SessionId::get_id();
    let copied = original;
    let raw = original.get();

    assert_eq!(original, copied);
    assert_eq!(original.get(), raw);
    assert_eq!(copied.get(), raw);
    assert_eq!(Uuid::try_parse(&raw.to_string()).unwrap(), raw);
}

#[test]
fn uuid_ids_can_be_generated_shared_and_returned_across_threads() {
    uid!(SessionId: Uuid, AssetId: Uuid);

    let original = SessionId::get_id();
    let original_raw = original.get();
    let barrier = std::sync::Barrier::new(8);

    let generated = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let shared = &original;
                let barrier = &barrier;

                scope.spawn(move || {
                    barrier.wait();
                    assert_eq!(shared.get(), original_raw);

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
    assert_eq!(original.get(), original_raw);

    let mut seen = std::collections::HashSet::new();
    seen.insert(original_raw);

    for (session, asset) in generated {
        for raw in [session.get(), asset.get()] {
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
