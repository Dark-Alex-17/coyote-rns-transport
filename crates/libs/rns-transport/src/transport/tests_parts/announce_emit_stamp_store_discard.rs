// Stamp files the transport does not adopt: each is named in a warning, a new stamp is
// ground once and the file is overwritten with it. Fixtures come from
// `announce_emit_stamp_store.rs`.

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn an_invalid_stamp_file_is_discarded_reground_and_overwritten() {
    install_test_logger();
    let fixture_stamp = stamp_fixture_hex(&dstamp_fixture()["stamp"]);
    let stamp = rmpv::Value::Binary(fixture_stamp.clone());
    let mut oversize = stamp_file_bytes(1, &[0; 14]);
    oversize.resize(1025, 0);
    let as_str = String::from_utf8(vec![b'a'; 14]).expect("ASCII");
    let as_array = fixture_stamp.iter().map(|byte| rmpv::Value::from(*byte)).collect();
    let mut trailing = stamp_file_bytes(1, &[0; 14]);
    trailing.push(0xc0);
    let cases: [(&str, Vec<u8>, &str); 12] = [
        ("stamp-store-garbage", b"\xc1not msgpack".to_vec(), "unreadable"),
        ("stamp-store-v2", stamp_file_bytes(2, &fixture_stamp), "version 2"),
        (
            "stamp-store-no-v",
            msgpack_bytes(&rmpv::Value::Map(vec![("stamp".into(), stamp.clone())])),
            "no version",
        ),
        (
            "stamp-store-no-stamp",
            msgpack_bytes(&rmpv::Value::Map(vec![("v".into(), 1.into())])),
            "unreadable: no stamp",
        ),
        (
            "stamp-store-array",
            msgpack_bytes(&rmpv::Value::Array(vec![1.into(), stamp])),
            "unreadable: not a msgpack map",
        ),
        ("stamp-store-empty", Vec::new(), "unreadable"),
        ("stamp-store-trailing", trailing, "unreadable: trailing bytes"),
        (
            "stamp-store-str",
            stamp_file_of(1.into(), as_str.into()),
            "unreadable: stamp is not msgpack bin",
        ),
        (
            "stamp-store-int-array",
            stamp_file_of(1.into(), rmpv::Value::Array(as_array)),
            "unreadable: stamp is not msgpack bin",
        ),
        ("stamp-store-oversize", oversize, "1025 bytes"),
        ("stamp-store-short", stamp_file_bytes(1, &fixture_stamp[..13]), "13 bytes"),
        ("stamp-store-below", stamp_file_bytes(1, &[0; 14]), "below"),
    ];
    for (name, file, reason) in cases {
        let root = tempfile::tempdir().expect("storage root");
        write_stamp_file(root.path(), &file);
        let gate = GatedGrind::default();
        gate.release();
        let transport = stamp_storing_transport(name, root.path(), gate.grind());

        let destination = transport.register_destination(emit_fixture_destination()).await;
        let path = stamp_file_path(root.path());
        wait_for_stored_stamp(&path, &emit_fixture_stamp()).await;
        assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()), "{name}");
        assert_eq!(gate.calls(), 1, "{name}: the discarded file is ground over once");

        let records = stamp_store_records_for(name);
        let path = path.display().to_string();
        assert!(
            records.iter().any(|(level, record)| *level == log::Level::Warn
                && record.contains(&dstamp_short())
                && record.contains(&path)
                && record.contains(reason)),
            "{name}: {records:?}"
        );
        transport.stop().await;
    }
}
