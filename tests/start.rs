//! Constant/runtime initialization, exhaustion, and competing thread scenarios.

use yaguid::{SetStartError, uid};

#[test]
fn declarations_accept_constant_expressions_and_default_starts() {
    const LAST_RESERVED_ID: u32 = 999;
    uid!(pub UserId: u32 = LAST_RESERVED_ID + 1, EntityId: u64 = 1_u64 << 40, MeshId: u32,);

    assert_eq!(UserId::get_id().get(), 1000);
    assert_eq!(UserId::try_get_id().unwrap().get(), 1001);
    assert_eq!(EntityId::get_id().get(), 1_u64 << 40);
    assert_eq!(EntityId::get_id().get(), (1_u64 << 40) + 1);
    assert_eq!(MeshId::get_id().get(), 1);
}

#[test]
fn runtime_start_overrides_the_default_once_without_allocating() {
    uid!(UserId: u32 = 1000, EntityId: u64);

    let last_saved_id = 5000_u32;
    assert_eq!(UserId::set_start(last_saved_id + 1), Ok(()));
    assert_eq!(EntityId::set_start(1_u64 << 40), Ok(()));
    assert_eq!(UserId::set_start(1), Err(SetStartError::AlreadyInitialized));
    assert_eq!(
        EntityId::set_start(1),
        Err(SetStartError::AlreadyInitialized)
    );
    assert_eq!(UserId::get_id().get(), 5001);
    assert_eq!(UserId::try_get_id().unwrap().get(), 5002);
    assert_eq!(EntityId::get_id().get(), 1_u64 << 40);
}

#[test]
fn zero_is_rejected_without_initializing_the_counter() {
    uid!(UserId: u32, EntityId: u64 = 1000);

    assert_eq!(UserId::set_start(0), Err(SetStartError::ZeroStart));
    assert_eq!(EntityId::set_start(0), Err(SetStartError::ZeroStart));
    assert_eq!(UserId::set_start(500), Ok(()));
    assert_eq!(UserId::get_id().get(), 500);
    assert_eq!(EntityId::get_id().get(), 1000);
}

#[test]
fn either_generation_method_prevents_late_configuration() {
    uid!(UserId: u32, EntityId: u64 = 1000);

    assert_eq!(UserId::get_id().get(), 1);
    assert_eq!(EntityId::try_get_id().unwrap().get(), 1000);
    assert_eq!(
        UserId::set_start(500),
        Err(SetStartError::AlreadyInitialized)
    );
    assert_eq!(
        EntityId::set_start(500),
        Err(SetStartError::AlreadyInitialized)
    );
    assert_eq!(UserId::get_id().get(), 2);
    assert_eq!(EntityId::get_id().get(), 1001);
}

#[test]
fn maximum_starts_issue_one_id_and_cannot_be_reinitialized() {
    uid!(UserId: u32 = u32::MAX, EntityId: u64);

    EntityId::set_start(u64::MAX).unwrap();
    assert_eq!(UserId::get_id().get(), u32::MAX);
    assert_eq!(EntityId::try_get_id().unwrap().get(), u64::MAX);
    assert_eq!(UserId::try_get_id(), None);
    assert_eq!(EntityId::try_get_id(), None);
    assert_eq!(UserId::set_start(1), Err(SetStartError::AlreadyInitialized));
    assert_eq!(
        EntityId::set_start(1),
        Err(SetStartError::AlreadyInitialized)
    );
    assert_eq!(UserId::try_get_id(), None);
    assert_eq!(EntityId::try_get_id(), None);
}

#[test]
fn only_one_concurrent_setter_succeeds() {
    uid!(UserId: u32);

    let barrier = std::sync::Barrier::new(8);
    let results = std::thread::scope(|scope| {
        let handles: Vec<_> = (1..=8)
            .map(|index| {
                let barrier = &barrier;
                scope.spawn(move || {
                    let start = index * 1000;
                    barrier.wait();
                    (start, UserId::set_start(start))
                })
            })
            .collect();

        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect::<Vec<_>>()
    });

    let winners: Vec<_> = results
        .iter()
        .filter(|(_, result)| result.is_ok())
        .collect();
    assert_eq!(winners.len(), 1);
    for (_, result) in &results {
        assert!(result.is_ok() || *result == Err(SetStartError::AlreadyInitialized));
    }
    let start = winners[0].0;
    assert_eq!(UserId::get_id().get(), start);
    assert_eq!(UserId::get_id().get(), start + 1);
}

#[test]
fn initialization_racing_with_generation_keeps_one_sequence() {
    uid!(UserId: u32);

    let barrier = std::sync::Barrier::new(16);
    let (configured, mut ids) = std::thread::scope(|scope| {
        let setter = scope.spawn(|| {
            barrier.wait();
            UserId::set_start(1000)
        });
        let readers: Vec<_> = (0..15)
            .map(|index| {
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    if index % 2 == 0 {
                        UserId::get_id().get()
                    } else {
                        UserId::try_get_id().unwrap().get()
                    }
                })
            })
            .collect();

        (
            setter.join().unwrap(),
            readers
                .into_iter()
                .map(|reader| reader.join().unwrap())
                .collect::<Vec<_>>(),
        )
    });

    let first = match configured {
        Ok(()) => 1000,
        Err(SetStartError::AlreadyInitialized) => 1,
        Err(error) => panic!("Unexpected initialization error: {error}"),
    };
    ids.sort_unstable();
    assert_eq!(ids, (first..first + 15).collect::<Vec<_>>());
    assert_eq!(UserId::get_id().get(), first + 15);
}

#[cfg(feature = "uuid")]
#[test]
fn uuid_declarations_can_be_mixed_with_custom_numeric_starts() {
    uid!(SessionId: Uuid, UserId: u32 = 1000, EntityId: u64 = 5000);

    EntityId::set_start(9000).unwrap();
    assert_eq!(SessionId::get_id().get().get_version_num(), 4);
    assert_eq!(UserId::get_id().get(), 1000);
    assert_eq!(EntityId::get_id().get(), 9000);
}
