// Auto-connect of discovered backbones, fed the discovery app data the pinned Python 1.6.2
// generator wrote for `localhost` on two fixed loopback ports.

use crate::discovery::worker::AutoconnectTiming;

/// Every test here dials the fixed ports the fixture names, and one listens on the first,
/// so they run one at a time.
static AUTOCONNECT_PORTS: Mutex<()> = Mutex::const_new(());

/// Short enough for a test; the 12 s default is checked in the driver's own tests.
const FAST_DETACH: Duration = Duration::from_secs(1);

/// The `name` auto-connect case: the app data, the record Python stored from it, and
/// whether Python's checks connect it.
fn autoconnect_case(name: &str) -> (Vec<u8>, serde_json::Value, bool) {
    let case = stamp_fixture()["discovery"]["autoconnect"]
        .as_array()
        .expect("auto-connect cases")
        .iter()
        .find(|case| case["name"] == name)
        .unwrap_or_else(|| panic!("no auto-connect case {name}"))
        .clone();
    let connects = case["python_connects"].as_bool().expect("python_connects");
    (stamp_fixture_hex(&case["app_data"]), case["record"].clone(), connects)
}

fn record_name(record: &serde_json::Value) -> String {
    record["name"].as_str().expect("record name").to_string()
}

fn record_port(record: &serde_json::Value) -> u16 {
    record["port"].as_u64().and_then(|port| u16::try_from(port).ok()).expect("record port")
}

/// Fails at once, naming the port, when something else holds it: these tests either
/// listen on it or rely on nothing answering there.
fn assert_port_free(port: u16) {
    if let Err(error) = std::net::TcpListener::bind(("127.0.0.1", port)) {
        panic!("loopback port {port} is taken, the auto-connect tests need it free: {error}");
    }
}

/// A Rust `TcpServer` on `127.0.0.1:port`, on its own transport.
struct LoopbackBackbone {
    transport: Transport,
}

impl LoopbackBackbone {
    async fn listen(port: u16) -> Self {
        assert_port_free(port);
        let identity = PrivateIdentity::new_from_rand(OsRng);
        let transport = Transport::new(TransportConfig::new("autoconnect-server", &identity, false));
        let server = TcpServer::new(format!("127.0.0.1:{port}"), transport.iface_manager());
        let status = server.runtime_status_handle();
        transport.iface_manager().lock().await.spawn(server, TcpServer::spawn);
        wait_for(&format!("the backbone on port {port} to listen"), || {
            (status.to_json()["listener_state"].as_str() == Some("listening")).then_some(())
        })
        .await;
        Self { transport }
    }
}

impl DiscoveryHarness {
    async fn start_autoconnect(&self, maximum: usize, timing: AutoconnectTiming) {
        let options = DiscoveryClientOptions::default()
            .with_autoconnect_discovered_interfaces(maximum)
            .with_autoconnect_timing(timing);
        self.transport.start_interface_discovery(options).await.expect("start");
    }

    /// Announces the `name` case from a fresh identity, waits until the worker stored it
    /// and returns the record Python stored from it.
    async fn announce_case(&self, name: &str) -> serde_json::Value {
        let (app_data, record, _) = autoconnect_case(name);
        let (packet, _) = rust_announce("discovery.interface", &app_data);
        self.inject(packet).await;
        self.log_line(&["discovered", &format!("{:?}", record_name(&record))]).await;
        record
    }

    /// The interfaces running under a discovered name, with their carrier state.
    async fn autoconnected(&self) -> Vec<(String, bool)> {
        let manager = self.transport.iface_manager();
        let manager = manager.lock().await;
        let mut found = manager
            .interface_hashes()
            .into_iter()
            .filter_map(|address| {
                let name = manager.display_name(&address)?.to_string();
                let online = manager.is_online(&address)?;
                name.starts_with("autoconnect ").then_some((name, online))
            })
            .collect::<Vec<_>>();
        found.sort();
        found
    }

    async fn wait_autoconnected(&self, what: &str, expected: &[(String, bool)]) {
        let deadline = Instant::now() + DISCOVERY_WAIT;
        loop {
            let found = self.autoconnected().await;
            if found == expected {
                return;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {what}: {found:?}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

#[tokio::test]
async fn a_python_backbone_announce_is_auto_connected_and_detached_once_offline() {
    let _ports = AUTOCONNECT_PORTS.lock().await;
    let (_, record, python_connects) = autoconnect_case("backbone");
    assert!(python_connects);
    let server = LoopbackBackbone::listen(record_port(&record)).await;
    let harness = DiscoveryHarness::new("autoconnect-teardown", lenient_policy()).await;
    let timing = AutoconnectTiming::new(Duration::from_millis(50), FAST_DETACH);
    harness.start_autoconnect(2, timing).await;

    harness.announce_case("backbone").await;
    let name = record_name(&record);
    harness.wait_autoconnected("the backbone to connect", &[(name.clone(), true)]).await;
    let (level, _) = harness.log_line(&["auto-connecting discovered interface", &name]).await;
    assert_eq!(level, log::Level::Info);

    // Only time offline counts, not time since the record was heard.
    tokio::time::sleep(FAST_DETACH * 2).await;
    assert_eq!(harness.autoconnected().await, [(name.clone(), true)]);

    server.transport.stop().await;
    harness.wait_autoconnected("the offline backbone to be detached", &[]).await;
    let (level, _) = harness.log_line(&[&name, "detaching"]).await;
    assert_eq!(level, log::Level::Debug);
    assert!(harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn announces_python_would_not_connect_are_not_connected() {
    let _ports = AUTOCONNECT_PORTS.lock().await;
    assert_port_free(record_port(&autoconnect_case("backbone").1));
    let harness = DiscoveryHarness::new("autoconnect-negatives", lenient_policy()).await;
    harness.start_autoconnect(12, AutoconnectTiming::default()).await;

    for name in ["tcp-server", "version-1.6.0", "not-transport"] {
        let (_, _, python_connects) = autoconnect_case(name);
        assert!(!python_connects, "{name}");
        harness.announce_case(name).await;
    }
    // Events are handled in order, so once this one is spawned the others were decided.
    let record = harness.announce_case("backbone").await;
    harness.wait_autoconnected("the backbone to be spawned", &[(record_name(&record), false)]).await;
    assert_eq!(harness.records().len(), 4);
    for name in ["autoconnect version-1.6.0", "autoconnect not-transport"] {
        let (level, _) = harness.log_line(&["not auto-connecting", name, "criteria"]).await;
        assert_eq!(level, log::Level::Debug);
    }
    assert!(harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn no_more_than_the_maximum_is_auto_connected() {
    let _ports = AUTOCONNECT_PORTS.lock().await;
    let (_, first, _) = autoconnect_case("backbone");
    assert_port_free(record_port(&first));
    let harness = DiscoveryHarness::new("autoconnect-maximum", lenient_policy()).await;
    harness.start_autoconnect(1, AutoconnectTiming::default()).await;

    harness.announce_case("backbone").await;
    let (_, second, python_connects) = autoconnect_case("second-backbone");
    assert!(python_connects);
    assert_ne!(record_port(&first), record_port(&second));
    harness.announce_case("second-backbone").await;
    // Read only after the second backbone was decided.
    harness.announce_case("tcp-server").await;

    assert_eq!(harness.autoconnected().await, [(record_name(&first), false)]);
    assert!(harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn the_maximum_is_capped_and_warned_about_in_the_log_as_python_does() {
    // (requested, caps disabled, "capped to 12" warned, "more than 6" warned)
    let cases = [
        (20, false, true, true),
        (7, false, false, true),
        (6, false, false, false),
        (20, true, false, false),
    ];
    for (requested, caps_disabled, capped, warned) in cases {
        let name = format!("autoconnect-caps-{requested}-{caps_disabled}");
        let harness = DiscoveryHarness::new(&name, lenient_policy()).await;
        let options = DiscoveryClientOptions::default()
            .with_autoconnect_discovered_interfaces(requested)
            .with_caps_disabled(caps_disabled);
        harness.transport.start_interface_discovery(options).await.expect("start");
        // The caps are logged when the worker starts, before it reads any announce, so once
        // this stored record is logged every warning the start made is in the log.
        harness.announce_case("tcp-server").await;

        let levels_of = |needle: &str| -> Vec<log::Level> {
            discovery_worker_records_for(&name)
                .into_iter()
                .filter(|(_, line)| line.contains(needle))
                .map(|(level, _)| level)
                .collect()
        };
        let expected = |logged: bool| if logged { vec![log::Level::Warn] } else { Vec::new() };
        let label = format!("{requested} requested, caps disabled {caps_disabled}");
        assert_eq!(levels_of("capped to 12"), expected(capped), "{label}");
        assert_eq!(levels_of("more than 6 auto-connect"), expected(warned), "{label}");
        assert!(harness.transport.stop_interface_discovery().await);
    }
}
