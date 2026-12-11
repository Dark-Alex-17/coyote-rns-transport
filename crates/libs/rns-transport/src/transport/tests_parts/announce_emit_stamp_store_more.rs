// More stamp file cases: a float version adopted as Python does, paths that are not
// regular files, the private modes of what is written, and a ground stamp the destination
// refuses. Fixtures come from `announce_emit_stamp_store.rs`.

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_stamp_file_with_a_float_version_one_is_adopted() {
    install_test_logger();
    let root = tempfile::tempdir().expect("storage root");
    let stamp = stamp_fixture_hex(&dstamp_fixture()["stamp"]);
    write_stamp_file(root.path(), &stamp_file_of(1.0.into(), rmpv::Value::Binary(stamp.clone())));
    let gate = GatedGrind::default();
    let transport = stamp_storing_transport("stamp-store-float-v", root.path(), gate.grind());

    let destination = transport.register_destination(emit_fixture_destination()).await;
    wait_for_stamp(&destination).await;
    assert_eq!(destination.lock().await.stamp().map(|stamp| stamp.to_vec()), Some(stamp));
    assert_eq!(gate.calls(), 0, "Python's v != 1 takes 1.0 as version 1");
    transport.stop().await;
}

/// Puts what `make` creates at the stamp path, then checks the load refuses it as not a
/// regular file without opening it and a ground stamp is still set in memory.
async fn assert_not_a_regular_file_is_discarded(name: &str, make: impl FnOnce(&std::path::Path)) {
    install_test_logger();
    let root = tempfile::tempdir().expect("storage root");
    let path = stamp_file_path(root.path());
    std::fs::create_dir_all(path.parent().expect("stamps dir")).expect("stamps dir");
    make(&path);
    let gate = GatedGrind::default();
    gate.release();
    let transport = stamp_storing_transport(name, root.path(), gate.grind());

    let destination = transport.register_destination(emit_fixture_destination()).await;
    wait_for_stamp(&destination).await;
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()), "{name}");
    assert_eq!(gate.calls(), 1, "{name}");
    let records = stamp_store_records_for(name);
    let path = path.display().to_string();
    assert!(
        records.iter().any(|(level, record)| *level == log::Level::Warn
            && record.contains(&dstamp_short())
            && record.contains(&path)
            && record.contains("not a regular file")),
        "{name}: {records:?}"
    );
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_directory_at_the_stamp_path_is_discarded() {
    assert_not_a_regular_file_is_discarded("stamp-store-directory", |path| {
        std::fs::create_dir(path).expect("directory at the stamp path");
    })
    .await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_directory_at_the_stamp_path_is_not_replaced_by_the_ground_stamp() {
    install_test_logger();
    let name = "stamp-store-directory-kept";
    let root = tempfile::tempdir().expect("storage root");
    let path = stamp_file_path(root.path());
    std::fs::create_dir_all(&path).expect("directory at the stamp path");
    let gate = GatedGrind::default();
    gate.release();
    let transport = stamp_storing_transport(name, root.path(), gate.grind());
    let mut channel = capture_iface(&transport).await;

    let destination = transport.register_destination(emit_fixture_destination()).await;
    transport.send_announce(&destination, None).await;
    next_announce(&mut channel, EMIT_WAIT).await.expect("the announce is sent");
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));
    assert!(path.is_dir(), "the directory at the stamp path is left in place");

    let records = stamp_store_records_for(name);
    assert!(
        records.iter().any(|(level, record)| *level == log::Level::Warn
            && record.contains("not stored")
            && record.contains(&dstamp_short())),
        "{records:?}"
    );
    transport.stop().await;
}

#[cfg(unix)]
#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_fifo_at_the_stamp_path_is_discarded_without_blocking() {
    assert_not_a_regular_file_is_discarded("stamp-store-fifo", |path| {
        let made = std::process::Command::new("mkfifo").arg(path).status().expect("run mkfifo");
        assert!(made.success(), "mkfifo {}", path.display());
    })
    .await;
}

#[cfg(unix)]
#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_stored_stamp_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    install_test_logger();
    let root = tempfile::tempdir().expect("storage root");
    let path = stamp_file_path(root.path());
    let directory = path.parent().expect("stamps dir").to_path_buf();
    std::fs::create_dir(&directory).expect("create permissive stamps directory");
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o755))
        .expect("set permissive directory mode");
    let gate = GatedGrind::default();
    gate.release();
    let transport = stamp_storing_transport("stamp-store-modes", root.path(), gate.grind());

    transport.register_destination(emit_fixture_destination()).await;
    wait_for_stored_stamp(&path, &emit_fixture_stamp()).await;
    transport.stop().await;
    let directory_mode =
        std::fs::metadata(&directory).expect("stamps directory metadata").permissions().mode()
            & 0o777;
    let file_mode =
        std::fs::metadata(&path).expect("stamp file metadata").permissions().mode() & 0o777;
    assert_eq!(directory_mode, 0o700);
    assert_eq!(file_mode, 0o600);
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_ground_stamp_the_destination_refuses_is_not_stored() {
    install_test_logger();
    let root = tempfile::tempdir().expect("storage root");
    let gate = GatedGrind::default();
    let transport = stamp_storing_transport("stamp-store-refused", root.path(), gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    gate.wait_for_calls(1).await;
    destination
        .lock()
        .await
        .set_target_value(emit_fixture_stamp_value() + 1.0)
        .expect("a target the fixture stamp misses");

    // The announce returns once a job that ground the refused stamp has ended.
    let (sent, ()) = tokio::join!(transport.try_send_announce(&destination, None), async {
        gate.release();
    });
    assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{sent:?}");
    assert!(destination.lock().await.stamp().is_none());
    assert!(!stamp_file_path(root.path()).exists(), "a refused stamp is not stored");
    transport.stop().await;
}
