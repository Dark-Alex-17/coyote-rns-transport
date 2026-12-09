// Announce stamps kept under the storage root as Python 1.6.2 `.dstamp` files: a stored
// stamp is adopted without a grind, a ground one is written where Python finds it, and a
// transport without a root touches no file. The `dstamp` fixture is the file Python wrote
// for the destination of the announce fixture. The discard cases live in
// `announce_emit_stamp_store_discard.rs`; both share the fixtures of
// `announce_emit_transport.rs` and the logger of `two_transport_loopback_requests_isolation.rs`.

use super::announce_emit::encode_stamp_file;

fn dstamp_fixture() -> serde_json::Value {
    stamp_fixture()["dstamp"].clone()
}

/// The short form of the fixture destination's address, as the stamp store logs it.
fn dstamp_short() -> String {
    let hash = dstamp_fixture()["destination_hash"].as_str().expect("destination_hash").to_owned();
    AddressHash::new_from_hex_string(&hash).expect("destination hash").short()
}

fn stamp_file_path(root: &std::path::Path) -> PathBuf {
    root.join("stamps").join(dstamp_fixture()["file_name"].as_str().expect("file_name"))
}

fn write_stamp_file(root: &std::path::Path, bytes: &[u8]) {
    let path = stamp_file_path(root);
    std::fs::create_dir_all(path.parent().expect("stamps dir")).expect("stamps dir");
    std::fs::write(path, bytes).expect("stamp file");
}

/// A Python-layout stamp file with the given version and stamp bytes.
fn stamp_file_bytes(v: i64, stamp: &[u8]) -> Vec<u8> {
    stamp_file_of(v.into(), rmpv::Value::Binary(stamp.to_vec()))
}

/// A Python-layout stamp file with the given `v` and `stamp` values, of any msgpack type.
fn stamp_file_of(v: rmpv::Value, stamp: rmpv::Value) -> Vec<u8> {
    msgpack_bytes(&rmpv::Value::Map(vec![
        ("v".into(), v),
        ("stamp".into(), stamp),
        ("value".into(), 25.0.into()),
        ("generated".into(), 1_765_000_000.0.into()),
    ]))
}

fn msgpack_bytes(value: &rmpv::Value) -> Vec<u8> {
    let mut bytes = Vec::new();
    rmpv::encode::write_value(&mut bytes, value).expect("msgpack");
    bytes
}

fn stamp_storing_transport(name: &str, root: &std::path::Path, grind: AnnounceGrind) -> Transport {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    config.set_storage_path(root.to_path_buf());
    Transport::with_announce_grind(config, grind)
}

/// The keys, version and stamp of the stamp file at `path`, or `None` while it does not
/// decode.
fn stored_stamp_file(path: &std::path::Path) -> Option<(Vec<String>, Option<i64>, Vec<u8>)> {
    let bytes = std::fs::read(path).ok()?;
    let rmpv::Value::Map(entries) = rmpv::decode::read_value(&mut bytes.as_slice()).ok()? else {
        return None;
    };
    let keys = entries.iter().filter_map(|(key, _)| key.as_str().map(str::to_owned)).collect();
    let field = |name: &str| entries.iter().find(|(key, _)| key.as_str() == Some(name));
    let v = field("v").and_then(|(_, v)| v.as_i64());
    let stamp = field("stamp").and_then(|(_, stamp)| stamp.as_slice().map(<[u8]>::to_vec))?;
    Some((keys, v, stamp))
}

/// Waits until the stamp file at `path` is a version 1 file holding `stamp`.
async fn wait_for_stored_stamp(path: &std::path::Path, stamp: &[u8]) {
    let stored = timeout(EMIT_WAIT, async {
        loop {
            if let Some((_, Some(1), stored)) = stored_stamp_file(path) {
                if stored == stamp {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    assert!(stored.is_ok(), "the stamp is stored, the file holds {:?}", stored_stamp_file(path));
}

/// The stamp store records a transport named `transport_name` logged so far, oldest first.
fn stamp_store_records_for(transport_name: &str) -> Vec<(log::Level, String)> {
    let needle = format!("tp({transport_name})");
    TEST_LOG
        .stamp_store_records
        .lock()
        .expect("stamp store record store")
        .iter()
        .filter(|(_, record)| record.contains(&needle))
        .cloned()
        .collect()
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_python_written_stamp_file_is_adopted_without_a_grind() {
    install_test_logger();
    let name = "stamp-store-hit";
    let root = tempfile::tempdir().expect("storage root");
    let file = stamp_fixture_hex(&dstamp_fixture()["file"]);
    write_stamp_file(root.path(), &file);
    let gate = GatedGrind::default();
    let transport = stamp_storing_transport(name, root.path(), gate.grind());
    let mut channel = capture_iface(&transport).await;

    let destination = transport.register_destination(emit_fixture_destination()).await;
    wait_for_stamp(&destination).await;
    let stamp = stamp_fixture_hex(&dstamp_fixture()["stamp"]);
    assert_eq!(destination.lock().await.stamp().map(|stamp| stamp.to_vec()), Some(stamp));
    transport.send_announce(&destination, None).await;
    let packet = next_announce(&mut channel, EMIT_WAIT).await.expect("the announce is sent");
    assert_eq!(stamp_value_of(&packet), dstamp_fixture()["loaded_value"].as_f64());

    assert_eq!(gate.calls(), 0, "the stored stamp spares the grind");
    transport.stop().await;
    assert_eq!(std::fs::read(stamp_file_path(root.path())).expect("stamp file"), file);
    let records = stamp_store_records_for(name);
    assert!(
        records.iter().all(|(level, _)| *level == log::Level::Debug)
            && records.iter().any(|(_, record)| record.contains("loaded")),
        "{records:?}"
    );
}

#[test]
fn the_stamp_file_encodes_byte_identical_to_python() {
    let fixture = dstamp_fixture();
    let stamp: [u8; 14] = stamp_fixture_hex(&fixture["stamp"]).try_into().expect("14-byte stamp");
    let encoded = encode_stamp_file(
        &stamp,
        fixture["value"].as_f64().expect("value"),
        fixture["generated"].as_f64().expect("generated"),
    )
    .expect("encoded");
    assert_eq!(hex::encode(encoded), fixture["file"].as_str().expect("file hex"));
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_missing_stamp_file_is_ground_and_written() {
    install_test_logger();
    let name = "stamp-store-missing";
    let root = tempfile::tempdir().expect("storage root");
    let gate = GatedGrind::default();
    gate.release();
    let transport = stamp_storing_transport(name, root.path(), gate.grind());

    let destination = transport.register_destination(emit_fixture_destination()).await;
    let path = stamp_file_path(root.path());
    wait_for_stored_stamp(&path, &emit_fixture_stamp()).await;
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));
    assert_eq!(gate.calls(), 1);
    let (keys, _, _) = stored_stamp_file(&path).expect("stamp file");
    assert_eq!(keys, ["v", "stamp", "value", "generated"], "Python's key order");

    let records = stamp_store_records_for(name);
    assert!(
        records.iter().all(|(level, _)| *level == log::Level::Debug)
            && records.iter().any(|(_, record)| record.contains("no stored stamp")),
        "{records:?}"
    );
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn without_a_storage_root_no_stamp_file_is_touched() {
    install_test_logger();
    let name = "stamp-store-no-root";
    let gate = GatedGrind::default();
    gate.release();
    let transport = emitting_transport(name, StampPolicy::python_1_6_2(), gate.grind());

    let destination = transport.register_destination(emit_fixture_destination()).await;
    wait_for_stamp(&destination).await;
    transport.try_send_announce(&destination, None).await.expect("the announce is sent");
    assert_eq!(gate.calls(), 1);
    let records = stamp_store_records_for(name);
    assert!(records.is_empty(), "no load or store is attempted: {records:?}");
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn an_unwritable_storage_root_warns_and_keeps_the_stamp_in_memory() {
    install_test_logger();
    let name = "stamp-store-unwritable";
    let dir = tempfile::tempdir().expect("temp dir");
    let root = dir.path().join("not-a-directory");
    std::fs::write(&root, b"a file where the root should be").expect("root file");
    let gate = GatedGrind::default();
    gate.release();
    let transport = stamp_storing_transport(name, &root, gate.grind());
    let mut channel = capture_iface(&transport).await;

    let destination = transport.register_destination(emit_fixture_destination()).await;
    transport.send_announce(&destination, None).await;
    let packet = next_announce(&mut channel, EMIT_WAIT).await.expect("the announce is sent");
    assert!(stamp_value_of(&packet).is_some(), "the announce carries the stamp");
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));

    let records = stamp_store_records_for(name);
    let short = dstamp_short();
    assert!(
        records.iter().any(|(level, record)| *level == log::Level::Warn
            && record.contains("not stored")
            && record.contains(&short)),
        "{records:?}"
    );
    transport.stop().await;
}
