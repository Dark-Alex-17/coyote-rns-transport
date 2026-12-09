// Received 1.6 announce stamps against the transport's StampPolicy, fed with the
// announces the pinned Python 1.6.2 generator wrote (`RNS/Identity.py:848-897`).

fn stamp_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../test-support/fixtures/rns_1_6_2_stamps.json"))
        .expect("reference fixture")
}

fn stamp_fixture_announce(name: &str) -> (serde_json::Value, Packet) {
    let case = stamp_fixture()["announce"]["cases"]
        .as_array()
        .expect("announce cases")
        .iter()
        .find(|case| case["name"] == name)
        .unwrap_or_else(|| panic!("no announce case {name}"))
        .clone();
    let raw = hex::decode(case["raw"].as_str().expect("raw hex")).expect("raw");
    let packet = Packet::from_bytes(&raw).expect("Python announce packet");
    (case, packet)
}

fn stamp_fixture_hex(value: &serde_json::Value) -> Vec<u8> {
    match value {
        serde_json::Value::Null => Vec::new(),
        serde_json::Value::String(text) => hex::decode(text).expect("hex"),
        other => panic!("expected null or a hex string, got {other}"),
    }
}

fn stamp_fixture_lr_cost() -> f64 {
    stamp_fixture()["announce"]["lr_cost"].as_f64().expect("lr_cost")
}

async fn stamp_policy_transport(policy: StampPolicy) -> (Transport, AddressHash) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new("stamp-policy", &identity, false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let iface = *transport.iface_manager().lock().await.new_channel(16).address();
    (transport, iface)
}

async fn feed_stamped_fixture(transport: &Transport, iface: AddressHash, packet: &Packet) {
    let handler = transport.get_handler();
    handle_announce(packet, handler.lock().await, iface, crate::iface::IfaceSource::None).await;
}

async fn admit_before_queue(transport: &Transport, iface: AddressHash, packet: &Packet) -> bool {
    super::announce::admit_announce_before_queue(
        packet,
        &transport.get_handler(),
        iface,
        crate::iface::IfaceSource::None,
    )
    .await
}

/// `prefix` followed by a known-format stamp block announcing link cost 12.5. Its stamp
/// is filler, valid only under a policy whose announce cost is 0.0.
fn cost_zero_stamped_app_data(prefix: &[u8]) -> Vec<u8> {
    let mut app_data = prefix.to_vec();
    app_data.extend_from_slice(&[0xC1, 0x00]);
    app_data.extend_from_slice(&[0x5a; 14]);
    app_data.extend_from_slice(&[0x80, 12]);
    app_data
}

fn cost_zero_policy() -> StampPolicy {
    StampPolicy::python_1_6_2().enforce(false).with_destination_cost(0.0).expect("cost 0.0")
}

async fn protocol_violations(transport: &Transport, iface: AddressHash) -> u64 {
    transport
        .iface_manager()
        .lock()
        .await
        .traffic_snapshots()
        .into_iter()
        .find(|snapshot| snapshot.address == iface)
        .expect("interface snapshot")
        .protocol_violations
}

#[tokio::test]
async fn enforcing_policy_drops_unstamped_and_understamped_announces() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let mut announce_rx = transport.recv_announces().await;

    for name in ["unstamped", "understamped", "extended-flag", "over-cap"] {
        let (_, packet) = stamp_fixture_announce(name);
        let admitted = super::announce::admit_announce_before_queue(
            &packet,
            &transport.get_handler(),
            iface,
            crate::iface::IfaceSource::None,
        )
        .await;
        assert!(!admitted, "{name} is refused before the queue");
        feed_stamped_fixture(&transport, iface, &packet).await;
        super::announce::handle_ingress_limited_announce(
            &packet,
            transport.get_handler().lock().await,
            iface,
            crate::iface::IfaceSource::None,
        )
        .await;

        assert!(announce_rx.try_recv().is_err(), "{name} emits no announce event");
        assert!(!transport.knows_destination(&packet.destination).await, "{name}");
        assert!(!transport.has_path(&packet.destination).await, "{name}");
        assert_eq!(transport.remote_link_cost(&packet.destination).await, None, "{name}");
    }
}

#[tokio::test]
async fn enforcing_policy_logs_one_debug_record_per_stamp_drop() {
    install_test_logger();
    let policy = StampPolicy::python_1_6_2();
    let below = format!("below {}", policy.destination_cost());
    let (transport, iface) = stamp_policy_transport(policy).await;

    for (name, reason) in [("unstamped", "no stamp"), ("understamped", "invalid stamp value")] {
        let (_, packet) = stamp_fixture_announce(name);
        let before = stamp_drop_records_for(packet.destination).len();
        feed_stamped_fixture(&transport, iface, &packet).await;

        let records = stamp_drop_records_for(packet.destination);
        assert_eq!(records.len(), before + 1, "{name} logs exactly one drop: {records:?}");
        let (level, message) = &records[before];
        assert_eq!(*level, log::Level::Debug, "{name}: {message}");
        assert!(message.contains(&packet.destination.to_string()), "{name}: {message}");
        assert!(message.contains(reason), "{name}: {message}");
        if name == "understamped" {
            assert!(message.contains(&below), "{name}: {message}");
        }
    }
}

#[tokio::test]
async fn an_unstamped_announce_clears_the_link_cost_of_a_stamped_one() {
    let policy = StampPolicy::python_1_6_2().enforce(false);
    let (transport, iface) = stamp_policy_transport(policy).await;
    let (_, stamped) = stamp_fixture_announce("stamped");
    let (_, unstamped) = stamp_fixture_announce("unstamped");
    assert_eq!(stamped.destination, unstamped.destination);

    feed_stamped_fixture(&transport, iface, &stamped).await;
    assert_eq!(
        transport.remote_link_cost(&stamped.destination).await,
        Some(stamp_fixture_lr_cost())
    );
    feed_stamped_fixture(&transport, iface, &unstamped).await;
    assert_eq!(transport.remote_link_cost(&unstamped.destination).await, None);
}

#[tokio::test]
async fn enforcing_policy_accepts_a_valid_stamp_and_strips_it() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let mut announce_rx = transport.recv_announces().await;
    let (case, packet) = stamp_fixture_announce("stamped");

    let admitted = super::announce::admit_announce_before_queue(
        &packet,
        &transport.get_handler(),
        iface,
        crate::iface::IfaceSource::None,
    )
    .await;
    assert!(admitted, "a valid stamp is admitted before the queue");
    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("stamped announce is accepted");
    assert_eq!(event.app_data.as_slice(), stamp_fixture_hex(&case["app_data"]));
    assert!(transport.has_path(&packet.destination).await);
    assert_eq!(
        transport.remote_link_cost(&packet.destination).await,
        Some(stamp_fixture_lr_cost())
    );
}

#[tokio::test]
async fn compatibility_toggle_keeps_unstamped_app_data_unchanged() {
    let policy = StampPolicy::python_1_6_2().enforce(false);
    let (transport, iface) = stamp_policy_transport(policy).await;
    let mut announce_rx = transport.recv_announces().await;
    let (case, packet) = stamp_fixture_announce("unstamped");

    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("unstamped announce is accepted");
    assert_eq!(event.app_data.as_slice(), stamp_fixture_hex(&case["app_data"]));
    assert_eq!(
        event.app_data.as_slice(),
        stamp_fixture_hex(&case["python_unenforced"]["app_data"])
    );
    assert_eq!(transport.remote_link_cost(&packet.destination).await, None);
}

#[tokio::test]
async fn compatibility_toggle_strips_a_valid_stamp_back_to_the_app_data() {
    let policy = StampPolicy::python_1_6_2().enforce(false);
    let (transport, iface) = stamp_policy_transport(policy).await;
    let mut announce_rx = transport.recv_announces().await;
    let (case, packet) = stamp_fixture_announce("stamped");

    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("stamped announce is accepted");
    assert!(!case["app_data"].is_null());
    assert_eq!(event.app_data.as_slice(), stamp_fixture_hex(&case["app_data"]));
    assert!(transport.has_path(&packet.destination).await);
}

#[tokio::test]
async fn compatibility_toggle_keeps_an_insufficient_stamp_in_the_app_data() {
    let policy = StampPolicy::python_1_6_2().enforce(false);
    let (transport, iface) = stamp_policy_transport(policy).await;
    let mut announce_rx = transport.recv_announces().await;
    let (case, packet) = stamp_fixture_announce("understamped");

    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("understamped announce is accepted");
    assert_eq!(
        event.app_data.as_slice(),
        stamp_fixture_hex(&case["python_unenforced"]["app_data"])
    );
    assert_eq!(transport.remote_link_cost(&packet.destination).await, None);
}

#[tokio::test]
async fn disabled_policy_still_strips_a_valid_stamp() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::disabled()).await;
    let mut announce_rx = transport.recv_announces().await;
    let (case, packet) = stamp_fixture_announce("stamped-no-app-data");

    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("stamped announce is accepted");
    assert!(case["app_data"].is_null());
    assert!(event.app_data.as_slice().is_empty());
    assert_eq!(
        transport.remote_link_cost(&packet.destination).await,
        Some(stamp_fixture_lr_cost())
    );
}

#[tokio::test]
async fn link_cost_is_recorded_for_path_responses_and_refused_paths() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let mut announce_rx = transport.recv_announces().await;
    let (_, mut packet) = stamp_fixture_announce("stamped");
    packet.context = PacketContext::PathResponse;
    let destination = packet.destination;

    feed_stamped_fixture(&transport, iface, &packet).await;
    assert!(announce_rx.try_recv().expect("path response is accepted").is_path_response);
    assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));

    transport.get_handler().lock().await.forget_remote_link_cost(&destination);
    feed_stamped_fixture(&transport, iface, &packet).await;
    assert!(announce_rx.try_recv().is_err(), "a replayed announce does not refresh the path");
    assert_eq!(
        transport.get_handler().lock().await.remote_link_cost(&destination),
        Some(stamp_fixture_lr_cost()),
        "the link cost is recorded although the path was not accepted"
    );

    transport.deregister_destination(&destination).await;
    assert_eq!(transport.remote_link_cost(&destination).await, None);
}

#[tokio::test]
async fn a_stamp_drop_before_the_queue_records_no_protocol_violation() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    for name in ["unstamped", "understamped", "extended-flag", "over-cap"] {
        let (_, packet) = stamp_fixture_announce(name);
        let handler = transport.get_handler();
        let admitted = super::announce::admit_announce_before_queue(
            &packet,
            &handler,
            iface,
            crate::iface::IfaceSource::None,
        )
        .await;
        assert!(!admitted, "{name}");
        assert_eq!(protocol_violations(&transport, iface).await, 0, "{name}");
    }

    let (case, _) = stamp_fixture_announce("stamped");
    let mut raw = stamp_fixture_hex(&case["raw"]);
    let last = raw.len() - 1;
    raw[last] ^= 0x01;
    let tampered = Packet::from_bytes(&raw).expect("still a packet");
    let handler = transport.get_handler();
    let admitted = super::announce::admit_announce_before_queue(
        &tampered,
        &handler,
        iface,
        crate::iface::IfaceSource::None,
    )
    .await;
    assert!(!admitted);
    assert_eq!(protocol_violations(&transport, iface).await, 1, "a bad signature still counts");
}

#[tokio::test]
async fn a_dropped_announce_is_cached_and_its_replay_is_not_revalidated() {
    install_test_logger();
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("unstamped");
    let before = stamp_drop_records_for(packet.destination).len();

    assert!(!admit_before_queue(&transport, iface, &packet).await);
    assert!(!admit_before_queue(&transport, iface, &packet).await, "the replay is refused");

    let records = stamp_drop_records_for(packet.destination);
    assert_eq!(records.len(), before + 1, "only the first copy is validated: {records:?}");
    assert_eq!(protocol_violations(&transport, iface).await, 0);
}

#[tokio::test]
async fn a_cached_entry_drops_a_valid_announce_without_validating() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    transport.get_handler().lock().await.invalid_announces.record(
        super::announce::InvalidAnnounceKey::of(&packet),
        super::announce::InvalidAnnounce::NoStamp,
    );

    assert!(!admit_before_queue(&transport, iface, &packet).await);
    assert_eq!(protocol_violations(&transport, iface).await, 0);
}

#[tokio::test]
async fn a_cached_insufficient_stamp_is_revalidated_once_it_meets_the_cost_then_forgotten() {
    use super::announce::{InvalidAnnounce, InvalidAnnounceKey};

    let policy = StampPolicy::python_1_6_2();
    let cost = policy.destination_cost();
    let (transport, iface) = stamp_policy_transport(policy).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    let key = InvalidAnnounceKey::of(&packet);
    let handler = transport.get_handler();
    let below = InvalidAnnounce::InsufficientStamp(cost - 1.0);

    handler.lock().await.invalid_announces.record(key, below);
    assert!(!admit_before_queue(&transport, iface, &packet).await, "below the cost it is refused");

    handler.lock().await.invalid_announces.record(key, InvalidAnnounce::InsufficientStamp(cost));
    assert!(admit_before_queue(&transport, iface, &packet).await, "at the cost it is validated");
    assert_eq!(
        handler.lock().await.invalid_announces.rejection(&key, f64::MAX),
        None,
        "the validated announce's entry is forgotten"
    );
}

#[tokio::test]
async fn a_ratchet_flag_flip_forgery_does_not_poison_the_genuine_announce() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, genuine) = stamp_fixture_announce("stamped");
    let mut forged = genuine.clone();
    forged.header.context_flag = crate::packet::ContextFlag::Set;
    assert_eq!(forged.hash(), genuine.hash(), "the packet hash ignores the context flag");

    assert!(!admit_before_queue(&transport, iface, &forged).await);
    assert_eq!(protocol_violations(&transport, iface).await, 1);
    assert!(admit_before_queue(&transport, iface, &genuine).await, "the genuine announce");
    assert!(!admit_before_queue(&transport, iface, &forged).await);
    assert_eq!(protocol_violations(&transport, iface).await, 1, "a cached forgery counts once");
}

#[tokio::test]
async fn replays_of_a_bad_signature_record_one_protocol_violation() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (case, _) = stamp_fixture_announce("stamped");
    let mut raw = stamp_fixture_hex(&case["raw"]);
    let last = raw.len() - 1;
    raw[last] ^= 0x01;
    let tampered = Packet::from_bytes(&raw).expect("still a packet");

    for _ in 0..3 {
        assert!(!admit_before_queue(&transport, iface, &tampered).await);
    }
    assert_eq!(protocol_violations(&transport, iface).await, 1, "only the validation counts");
}

#[tokio::test]
async fn a_refused_announce_for_an_unknown_destination_records_no_link_cost() {
    // Emission off: registering would otherwise turn on stamping for the local
    // destination, whose announce here carries a hand-built block instead.
    let (transport, iface) = stamp_policy_transport(cost_zero_policy().with_emit(false)).await;
    let local = transport
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("probe", "local"),
        )
        .await;
    let packet = local
        .lock()
        .await
        .announce(OsRng, Some(&cost_zero_stamped_app_data(b"own")))
        .expect("announce");
    feed_stamped_fixture(&transport, iface, &packet).await;
    assert!(
        !transport.has_path(&packet.destination).await,
        "a local destination's path is refused"
    );
    assert_eq!(transport.remote_link_cost(&packet.destination).await, None);
    assert!(transport.get_handler().lock().await.remote_link_costs.is_empty());

    let mut remote = SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("probe", "remote"),
    );
    let packet =
        remote.announce(OsRng, Some(&cost_zero_stamped_app_data(b"remote"))).expect("announce");
    feed_stamped_fixture(&transport, iface, &packet).await;
    assert_eq!(transport.remote_link_cost(&packet.destination).await, Some(12.5), "control");
}

#[tokio::test]
async fn a_valid_stamp_is_stripped_from_a_ratchet_announce() {
    // A ratchet announce built here needs a stamp ground at its own material, and one
    // valid at the default cost cannot be ground in a unit test, so this runs under
    // announce cost 0.0; the Python ratcheted fixture case covers the default cost.
    let temp = tempfile::tempdir().expect("tempdir");
    let (transport, iface) = stamp_policy_transport(cost_zero_policy()).await;
    let mut announce_rx = transport.recv_announces().await;
    let mut destination = SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("probe", "ratchet-stamp"),
    );
    destination.enable_ratchets(temp.path().join("ratchets")).expect("enable ratchets");
    let packet = destination
        .announce(OsRng, Some(&cost_zero_stamped_app_data(b"ratchet")))
        .expect("announce");
    let packet = Packet::from_bytes(&packet.to_bytes().expect("bytes")).expect("parse");

    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("ratchet announce is accepted");
    assert!(event.ratchet.is_some(), "the announce carries a ratchet");
    assert_eq!(event.app_data.as_slice(), b"ratchet", "stamp block stripped");
    assert_eq!(transport.remote_link_cost(&packet.destination).await, Some(12.5));
}

#[tokio::test]
async fn an_unstamped_cached_announce_is_restored_under_enforcement() {
    let temp = tempfile::tempdir().expect("tempdir");
    let (saving, iface) = stamp_policy_transport(StampPolicy::disabled()).await;
    let (_, packet) = stamp_fixture_announce("unstamped");
    feed_stamped_fixture(&saving, iface, &packet).await;
    assert!(saving.has_path(&packet.destination).await);
    assert_eq!(saving.save_reticulum_path_table(temp.path()).await.expect("save"), 1);

    let (restored, restored_iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    assert_eq!(restored_iface, iface, "test relies on deterministic iface hashes");
    assert_eq!(restored.restore_reticulum_path_table(temp.path()).await.expect("restore"), 1);
    assert!(restored.has_path(&packet.destination).await, "restore never drops for the stamp");
}

#[tokio::test]
async fn cleanup_keeps_only_link_costs_with_a_path_or_an_output_destination() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    feed_stamped_fixture(&transport, iface, &packet).await;
    let orphan = AddressHash::new_from_rand(OsRng);
    transport.get_handler().lock().await.record_remote_link_cost(orphan, Some(1.0));

    super::jobs::handle_cleanup(transport.get_handler().lock().await).await;

    assert_eq!(transport.remote_link_cost(&orphan).await, None, "no path, no output destination");
    assert_eq!(
        transport.remote_link_cost(&packet.destination).await,
        Some(stamp_fixture_lr_cost()),
        "the announced destination keeps its path and its cost"
    );
}
