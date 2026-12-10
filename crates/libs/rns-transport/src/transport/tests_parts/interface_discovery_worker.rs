// The interface discovery worker fed through a real interface channel with the full
// discovery announces the pinned Python 1.6.2 generator wrote (`RNS/Discovery.py:91-120`).

use crate::discovery::worker::{DiscoveryClientOptions, DiscoveryStartError};
use crate::discovery::{DiscoveredInterface, InterfaceDiscoveryStore};

const DISCOVERY_WAIT: Duration = Duration::from_secs(5);

fn discovery_packets() -> serde_json::Value {
    stamp_fixture()["discovery"]["announce_packets"].clone()
}

/// The Python packet of the `name` case and the record Python stored from it.
fn discovery_case(name: &str) -> (Packet, serde_json::Value) {
    let case = discovery_packets()["cases"]
        .as_array()
        .expect("discovery cases")
        .iter()
        .find(|case| case["name"] == name)
        .unwrap_or_else(|| panic!("no discovery case {name}"))
        .clone();
    let raw = stamp_fixture_hex(&case["raw"]);
    (Packet::from_bytes(&raw).expect("Python discovery announce"), case["record"].clone())
}

fn discovery_network_identity() -> PrivateIdentity {
    PrivateIdentity::from_private_key_bytes(&stamp_fixture_hex(
        &discovery_packets()["network_identity_private_key"],
    ))
    .expect("fixture network identity")
}

fn discovery_source() -> AddressHash {
    *discovery_network_identity().address_hash()
}

/// A stamp policy that checks stamps as Python 1.6.2 does but lets the unstamped announces
/// these tests build in Rust through.
fn lenient_policy() -> StampPolicy {
    StampPolicy::python_1_6_2().enforce(false)
}

/// An unstamped announce of `aspects` from a fresh identity carrying `app_data`, and that
/// identity's hash.
fn rust_announce(aspects: &str, app_data: &[u8]) -> (Packet, AddressHash) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let source = *identity.address_hash();
    let mut destination =
        SingleInputDestination::new(identity, DestinationName::new("rnstransport", aspects));
    (destination.announce(OsRng, Some(app_data)).expect("announce"), source)
}

async fn wait_for<T>(what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + DISCOVERY_WAIT;
    loop {
        if let Some(found) = probe() {
            return found;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

struct DiscoveryHarness {
    name: String,
    transport: Transport,
    iface: AddressHash,
    rx: crate::iface::InterfaceRxSender,
    _tx: crate::iface::InterfaceTxReceiver,
    root: tempfile::TempDir,
}

impl DiscoveryHarness {
    async fn new(name: &str, policy: StampPolicy) -> Self {
        install_test_logger();
        let root = tempfile::tempdir().expect("tempdir");
        let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
        config.set_stamp_policy(policy);
        config.set_storage_path(root.path().to_path_buf());
        let transport = Transport::new(config);
        let channel = {
            let manager = transport.iface_manager();
            let mut manager = manager.lock().await;
            let channel = manager.new_channel(16);
            // Ingress control would hold the short announce bursts these tests inject.
            let config = crate::iface::InterfaceSharedConfig {
                ingress_control: Some(false),
                ..Default::default()
            };
            assert!(manager.set_shared_config(*channel.address(), config));
            channel
        };
        let iface = *channel.address();
        let (rx, tx) = channel.split();
        Self { name: name.to_string(), transport, iface, rx, _tx: tx, root }
    }

    async fn inject(&self, packet: Packet) {
        self.rx
            .send(RxMessage { address: self.iface, packet, source: Default::default() })
            .await
            .expect("interface rx channel open");
    }

    /// Injects `packet` and waits until the transport has a path to it, so the announce
    /// went through ingress and was published.
    async fn inject_and_route(&self, packet: Packet) {
        let destination = packet.destination;
        self.inject(packet).await;
        let deadline = Instant::now() + DISCOVERY_WAIT;
        while !self.transport.has_path(&destination).await {
            assert!(Instant::now() < deadline, "the announce was not routed");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    fn records_in(root: &std::path::Path) -> Vec<DiscoveredInterface> {
        InterfaceDiscoveryStore::new(root)
            .list(crate::ratchets::now_secs(), &[], Default::default())
            .expect("list discovered interfaces")
    }

    fn records(&self) -> Vec<DiscoveredInterface> {
        Self::records_in(self.root.path())
    }

    async fn stored(&self) -> DiscoveredInterface {
        let mut records = wait_for("a stored record", || {
            let records = self.records();
            (!records.is_empty()).then_some(records)
        })
        .await;
        assert_eq!(records.len(), 1, "one discovered interface");
        records.remove(0)
    }

    async fn log_line(&self, needles: &[&str]) -> (log::Level, String) {
        wait_for(&format!("a discovery log line with {needles:?}"), || {
            discovery_worker_records_for(&self.name)
                .into_iter()
                .find(|(_, line)| needles.iter().all(|needle| line.contains(needle)))
        })
        .await
    }

    async fn announce_receivers(&self) -> usize {
        self.transport.get_handler().lock().await.announce_tx.receiver_count()
    }
}

fn assert_matches_python(record: &DiscoveredInterface, expected: &serde_json::Value) {
    let text = |key: &str| expected[key].as_str().unwrap_or_else(|| panic!("record {key}"));
    let number = |key: &str| expected[key].as_f64().unwrap_or_else(|| panic!("record {key}"));
    assert_eq!(record.interface_type, text("type"));
    assert_eq!(Some(record.transport), expected["transport"].as_bool());
    assert_eq!(record.name, text("name"));
    assert_eq!(record.value, number("value"));
    assert_eq!(record.transport_id, text("transport_id"));
    assert_eq!(record.network_id, text("network_id"));
    assert_eq!(record.dst_cost, Some(number("dst_cost")));
    assert_eq!(record.pr_cost, Some(number("pr_cost")));
    assert_eq!(Some(u64::from(record.hops)), expected["hops"].as_u64());
    assert_eq!(record.latitude, Some(number("latitude")));
    assert_eq!(record.longitude, Some(number("longitude")));
    assert_eq!(record.height, Some(number("height")));
    assert_eq!(record.reachable_on.as_deref(), Some(text("reachable_on")));
    assert_eq!(record.port.map(u64::from), expected["port"].as_u64());
    assert_eq!(record.impl_name.as_deref(), Some(text("impl_name")));
    assert_eq!(record.version.as_deref(), Some(text("version")));
    assert_eq!(hex::encode(&record.discovery_hash), text("discovery_hash"));
    assert_eq!(hex::encode(&record.stamp), text("stamp"));
    assert_eq!(record.heard_count, 0);
}

#[tokio::test]
async fn python_discovery_announce_from_an_interface_is_stored_like_python() {
    let harness = DiscoveryHarness::new("discovery-plain", StampPolicy::python_1_6_2()).await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    let (packet, expected) = discovery_case("plain");
    harness.inject(packet).await;

    assert_matches_python(&harness.stored().await, &expected);
    assert_eq!(expected["network_id"], discovery_source().to_hex_string());
    let (level, _) = harness.log_line(&["discovered \"BackboneInterface\" 1 hop(s) away"]).await;
    assert_eq!(level, log::Level::Debug);
}

#[tokio::test]
async fn encrypted_python_discovery_announce_is_decrypted_with_the_network_identity() {
    let harness = DiscoveryHarness::new("discovery-encrypted", StampPolicy::python_1_6_2()).await;
    assert!(harness.transport.set_network_identity(discovery_network_identity()).await);
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    let (packet, expected) = discovery_case("encrypted");
    harness.inject(packet).await;
    assert_matches_python(&harness.stored().await, &expected);
}

#[tokio::test]
async fn a_network_identity_set_after_start_decrypts_later_announces() {
    let harness = DiscoveryHarness::new("discovery-late-identity", StampPolicy::python_1_6_2()).await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    assert!(harness.transport.set_network_identity(discovery_network_identity()).await);
    let (packet, expected) = discovery_case("encrypted");
    harness.inject(packet).await;
    assert_matches_python(&harness.stored().await, &expected);
}

#[tokio::test]
async fn encrypted_announce_without_a_network_identity_is_dropped_and_logged() {
    let harness = DiscoveryHarness::new("discovery-no-identity", StampPolicy::python_1_6_2()).await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    harness.inject(discovery_case("encrypted").0).await;
    let short = discovery_source().short();
    let (level, line) =
        harness.log_line(&[short.as_str(), "encrypted, no network identity"]).await;
    assert_eq!(level, log::Level::Debug);
    assert!(!line.contains(&discovery_source().to_hex_string()), "{line}");
    assert!(harness.records().is_empty());
}

#[tokio::test]
async fn encrypted_announce_under_another_network_identity_is_dropped_and_logged() {
    let harness = DiscoveryHarness::new("discovery-wrong-identity", StampPolicy::python_1_6_2()).await;
    assert!(harness.transport.set_network_identity(PrivateIdentity::new_from_rand(OsRng)).await);
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    harness.inject(discovery_case("encrypted").0).await;
    let short = discovery_source().short();
    let (level, line) = harness.log_line(&[short.as_str(), "could not be decrypted"]).await;
    assert_eq!(level, log::Level::Debug);
    assert!(!line.contains(&discovery_source().to_hex_string()), "{line}");
    assert!(harness.records().is_empty());
}

#[tokio::test]
async fn announces_of_another_aspect_are_ignored() {
    let harness = DiscoveryHarness::new("discovery-other-aspect", lenient_policy()).await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    let app_data = stamp_fixture_hex(&discovery_packets()["cases"][0]["app_data"]);
    let (other, other_source) = rust_announce("discovery.other", &app_data);
    harness.inject_and_route(other).await;
    let (packet, expected) = discovery_case("plain");
    harness.inject(packet).await;

    // A stored twin would have made this a second sighting of the same interface.
    assert_matches_python(&harness.stored().await, &expected);
    let short = other_source.short();
    assert!(discovery_worker_records_for(&harness.name).iter().all(|(_, l)| !l.contains(&short)));
}

#[tokio::test]
async fn a_source_outside_the_allowed_sources_is_dropped() {
    let harness = DiscoveryHarness::new("discovery-sources", StampPolicy::python_1_6_2()).await;
    let options = DiscoveryClientOptions::default()
        .with_sources([AddressHash::new([0x42; 16])]);
    harness.transport.start_interface_discovery(options).await.expect("start");
    harness.inject(discovery_case("plain").0).await;
    let short = discovery_source().short();
    let (level, _) = harness.log_line(&[short.as_str(), "not an allowed network"]).await;
    assert_eq!(level, log::Level::Debug);
    assert!(harness.records().is_empty());
}

#[tokio::test]
async fn an_announce_below_the_required_value_is_dropped() {
    let harness = DiscoveryHarness::new("discovery-value", StampPolicy::python_1_6_2()).await;
    let (packet, expected) = discovery_case("plain");
    let value = expected["value"].as_f64().expect("value");
    let options = DiscoveryClientOptions::default().with_required_value(value + 1.0);
    harness.transport.start_interface_discovery(options).await.expect("start");
    harness.inject(packet).await;
    let short = discovery_source().short();
    harness.log_line(&[short.as_str(), "below the required value"]).await;
    assert!(harness.records().is_empty());
}

#[tokio::test]
async fn malformed_discovery_app_data_is_dropped_and_logged() {
    let harness = DiscoveryHarness::new("discovery-malformed", lenient_policy()).await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    let garbage = [[0x00].as_slice(), &[0xa5; 39]].concat();
    let mut sources = Vec::new();
    for app_data in [vec![0x00], garbage] {
        let (packet, source) = rust_announce("discovery.interface", &app_data);
        sources.push(source);
        harness.inject_and_route(packet).await;
    }
    let (packet, expected) = discovery_case("plain");
    harness.inject(packet).await;

    assert_matches_python(&harness.stored().await, &expected);
    for source in sources {
        let short = source.short();
        let (level, _) = harness.log_line(&[short.as_str(), "ignored"]).await;
        assert_eq!(level, log::Level::Debug);
    }
}

#[tokio::test]
async fn path_responses_are_not_stored() {
    let harness = DiscoveryHarness::new("discovery-path-response", lenient_policy()).await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    let mut announces = harness.transport.recv_announces().await;
    let (mut packet, _) = discovery_case("plain");
    packet.context = PacketContext::PathResponse;
    harness.inject(packet).await;
    let event = timeout(DISCOVERY_WAIT, announces.recv()).await.expect("event").expect("open");
    assert!(event.is_path_response);

    let (barrier, barrier_source) = rust_announce("discovery.interface", &[0x00]);
    harness.inject(barrier).await;
    harness.log_line(&[barrier_source.short().as_str(), "ignored"]).await;
    assert!(harness.records().is_empty());
    let short = discovery_source().short();
    assert!(discovery_worker_records_for(&harness.name).iter().all(|(_, l)| !l.contains(&short)));
}

#[tokio::test]
async fn discovery_is_off_until_started() {
    let harness = DiscoveryHarness::new("discovery-off", StampPolicy::python_1_6_2()).await;
    let baseline = harness.announce_receivers().await;
    harness.inject_and_route(discovery_case("plain").0).await;
    assert_eq!(harness.announce_receivers().await, baseline);
    assert!(!harness.root.path().join("discovery").exists());
}

#[tokio::test]
async fn stop_interface_discovery_joins_the_worker_and_stores_nothing_more() {
    let harness = DiscoveryHarness::new("discovery-stop", StampPolicy::python_1_6_2()).await;
    let baseline = harness.announce_receivers().await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    assert_eq!(harness.announce_receivers().await, baseline + 1);

    assert!(harness.transport.stop_interface_discovery().await);
    assert_eq!(harness.announce_receivers().await, baseline);
    harness.inject_and_route(discovery_case("plain").0).await;
    assert!(harness.records().is_empty());
    assert!(!harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn transport_stop_ends_the_worker_and_refuses_a_later_start() {
    let harness = DiscoveryHarness::new("discovery-transport-stop", StampPolicy::python_1_6_2()).await;
    let baseline = harness.announce_receivers().await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    harness.transport.stop().await;
    assert_eq!(harness.announce_receivers().await, baseline);
    assert!(matches!(
        harness.transport.start_interface_discovery(Default::default()).await,
        Err(DiscoveryStartError::TransportStopped)
    ));
    assert!(!harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn a_second_start_is_refused_and_the_first_options_stay_in_force() {
    let harness = DiscoveryHarness::new("discovery-twice", StampPolicy::python_1_6_2()).await;
    let first = DiscoveryClientOptions::default()
        .with_sources([AddressHash::new([0x42; 16])]);
    harness.transport.start_interface_discovery(first).await.expect("first start");
    assert!(matches!(
        harness.transport.start_interface_discovery(Default::default()).await,
        Err(DiscoveryStartError::AlreadyRunning)
    ));
    harness.inject(discovery_case("plain").0).await;
    harness.log_line(&[discovery_source().short().as_str(), "not an allowed network"]).await;
    assert!(harness.records().is_empty());

    assert!(harness.transport.stop_interface_discovery().await);
    harness.transport.start_interface_discovery(Default::default()).await.expect("restart");
    assert!(harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn dropping_the_transport_ends_the_worker() {
    let harness = DiscoveryHarness::new("discovery-drop", StampPolicy::python_1_6_2()).await;
    let handler = harness.transport.get_handler();
    let baseline = harness.announce_receivers().await;
    harness.transport.start_interface_discovery(Default::default()).await.expect("start");
    assert_eq!(harness.announce_receivers().await, baseline + 1);
    drop(harness);

    let deadline = Instant::now() + DISCOVERY_WAIT;
    while handler.lock().await.announce_tx.receiver_count() != baseline {
        assert!(Instant::now() < deadline, "the worker outlived its transport");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn start_needs_a_storage_root_and_the_options_root_wins() {
    let transport = Transport::new(TransportConfig::new(
        "discovery-no-root",
        &PrivateIdentity::new_from_rand(OsRng),
        false,
    ));
    assert!(matches!(
        transport.start_interface_discovery(Default::default()).await,
        Err(DiscoveryStartError::NoStoragePath)
    ));

    let harness = DiscoveryHarness::new("discovery-options-root", StampPolicy::python_1_6_2()).await;
    let options_root = tempfile::tempdir().expect("tempdir");
    let options = DiscoveryClientOptions::default().with_storage_path(options_root.path());
    harness.transport.start_interface_discovery(options).await.expect("start");
    assert!(options_root.path().join("discovery/interfaces").is_dir());
    harness.inject(discovery_case("plain").0).await;
    wait_for("a record under the options root", || {
        (DiscoveryHarness::records_in(options_root.path()).len() == 1).then_some(())
    })
    .await;
    assert!(!harness.root.path().join("discovery").exists());
}

#[tokio::test]
async fn a_lagged_announce_stream_is_warned_and_the_worker_continues() {
    use crate::discovery::worker::{spawn, WorkerSettings};

    install_test_logger();
    let name = "discovery-lagged";
    let transport =
        Transport::new(TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false));
    let root = tempfile::tempdir().expect("tempdir");
    let source = PrivateIdentity::new_from_rand(OsRng);
    let event = || AnnounceEvent {
        destination: Arc::new(Mutex::new(SingleOutputDestination::new(
            *source.as_identity(),
            DestinationName::new("rnstransport", "discovery.interface"),
        ))),
        app_data: PacketDataBuffer::new_from_slice(&[0x00]),
        ratchet: None,
        name_hash: DestinationName::new("rnstransport", "discovery.interface")
            .as_name_hash_slice()
            .try_into()
            .expect("name hash"),
        hops: 1,
        interface: Vec::new(),
        is_path_response: false,
        emitted: 0,
        random_blob: [0; crate::destination::RAND_HASH_LENGTH],
    };
    let (announce_tx, announces) = broadcast::channel(1);
    for _ in 0..3 {
        assert!(announce_tx.send(event()).is_ok(), "receiver subscribed");
    }
    let settings = WorkerSettings::new(
        &DiscoveryClientOptions::default(),
        InterfaceDiscoveryStore::new(root.path()),
    );
    let worker = spawn(
        name.to_string(),
        announces,
        transport.get_handler(),
        transport.iface_manager(),
        settings,
        CancellationToken::new(),
    );

    let short = source.as_identity().address_hash.short();
    let records = || discovery_worker_records_for(name);
    wait_for("the lag warning and the next announce", || {
        let records = records();
        let lagged = records.iter().position(|(level, line)| {
            *level == log::Level::Warn && line.contains("skipped 2 announce(s)")
        })?;
        records[lagged..].iter().any(|(_, line)| line.contains(&short)).then_some(())
    })
    .await;

    drop(announce_tx);
    wait_for("the worker to end", || worker.is_finished().then_some(())).await;
    assert!(records().iter().any(|(level, line)| {
        *level == log::Level::Debug && line.contains("announce stream closed")
    }));
    worker.join(Instant::now() + DISCOVERY_WAIT, name).await;
}
