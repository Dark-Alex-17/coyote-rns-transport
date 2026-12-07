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
    value.as_str().map_or_else(Vec::new, |text| hex::decode(text).expect("hex"))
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

#[tokio::test]
async fn enforcing_policy_drops_unstamped_and_understamped_announces() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let mut announce_rx = transport.recv_announces().await;

    for name in ["unstamped", "understamped", "extended-flag"] {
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
    assert_eq!(transport.remote_link_cost(&packet.destination).await, Some(stamp_fixture_lr_cost()));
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
    assert_eq!(event.app_data.as_slice(), stamp_fixture_hex(&case["python_unenforced"]["app_data"]));
    assert_eq!(transport.remote_link_cost(&packet.destination).await, None);
}

#[tokio::test]
async fn compatibility_toggle_keeps_an_insufficient_stamp_in_the_app_data() {
    let policy = StampPolicy::python_1_6_2().enforce(false);
    let (transport, iface) = stamp_policy_transport(policy).await;
    let mut announce_rx = transport.recv_announces().await;
    let (case, packet) = stamp_fixture_announce("understamped");

    feed_stamped_fixture(&transport, iface, &packet).await;

    let event = announce_rx.try_recv().expect("understamped announce is accepted");
    assert_eq!(event.app_data.as_slice(), stamp_fixture_hex(&case["python_unenforced"]["app_data"]));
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
    assert_eq!(transport.remote_link_cost(&packet.destination).await, Some(stamp_fixture_lr_cost()));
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
async fn expiring_the_path_forgets_the_link_cost() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("stamped");

    feed_stamped_fixture(&transport, iface, &packet).await;
    assert_eq!(transport.remote_link_cost(&packet.destination).await, Some(stamp_fixture_lr_cost()));

    assert!(transport.expire_path(&packet.destination).await);
    assert_eq!(transport.remote_link_cost(&packet.destination).await, None);
}

#[tokio::test]
async fn expiring_paths_via_a_transport_forgets_only_the_costs_of_the_paths_it_removed() {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    let destination = packet.destination;
    feed_stamped_fixture(&transport, iface, &packet).await;
    let via = transport.get_handler().lock().await.path_table.get(&destination).expect("path").received_from;
    let pathless = AddressHash::new_from_rand(OsRng);
    transport.get_handler().lock().await.record_remote_link_cost(pathless, Some(1.0));

    assert_eq!(transport.expire_paths_via(&AddressHash::new_from_rand(OsRng)).await, 0);
    assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));
    assert_eq!(transport.remote_link_cost(&pathless).await, Some(1.0));

    assert_eq!(transport.expire_paths_via(&via).await, 1);
    assert_eq!(transport.remote_link_cost(&destination).await, None, "its path was removed");
    assert_eq!(transport.remote_link_cost(&pathless).await, Some(1.0), "it had no path");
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
