#![cfg(feature = "uuid")]

use yaguid::{Uuid, uid};

mod ids {
    yaguid::uid!(pub SessionId: Uuid, pub(crate) AssetId: Uuid);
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
