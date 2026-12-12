//! `Transport::start_interface_discovery` and `stop_interface_discovery` exercised from
//! outside the crate, through the public API only, with the pinned Python 1.6.2 discovery
//! announces from the stamp fixture fed through a real TCP listener interface.
//!
//! - a received discovery announce is stored at `<storage>/discovery/interfaces/<discovery
//!   hash>` with the fields Python records (`RNS/Discovery.py`);
//! - discovery is off until started, and a start does not replay announces heard before it;
//! - the legacy 20-round workblock is accepted and the required value is enforced, with a
//!   value exactly at the requirement accepted and 0, NaN and infinities mapped to 16;
//! - a listed source is stored, and a second sighting updates the one record;
//! - a failed start leaves no worker, and a restart takes the new options;
//! - a hostile burst of discovery-aspect announces never stops the worker.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rns_transport::destination::{DestinationName, SingleInputDestination};
use rns_transport::discovery::worker::{DiscoveryClientOptions, DiscoveryStartError};
use rns_transport::discovery::{DiscoveredInterface, InterfaceDiscoveryStore};
use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::hdlc::Hdlc;
use rns_transport::iface::tcp_server::TcpServer;
use rns_transport::iface::{InterfaceSharedConfig, RxMessage};
use rns_transport::packet::Packet;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::{Transport, TransportConfig};
use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

#[path = "support/free_loopback_port.rs"]
mod free_loopback_port;
use free_loopback_port::free_loopback_port;

const WAIT: Duration = Duration::from_secs(8);
const SETTLE: Duration = Duration::from_millis(800);
const POLL: Duration = Duration::from_millis(20);
/// Gap between frames, so announce ingress sees them one at a time.
const FRAME_GAP: Duration = Duration::from_millis(50);

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json"))
        .expect("stamp fixture json")
}

fn hex_field(value: &Value) -> Vec<u8> {
    hex::decode(value.as_str().expect("hex string")).expect("hex")
}

fn case(name: &str) -> Value {
    fixture()["discovery"]["announce_packets"]["cases"]
        .as_array()
        .expect("discovery announce cases")
        .iter()
        .find(|case| case["name"] == name)
        .unwrap_or_else(|| panic!("no discovery announce case {name}"))
        .clone()
}

fn network_identity() -> PrivateIdentity {
    PrivateIdentity::from_private_key_bytes(&hex_field(
        &fixture()["discovery"]["announce_packets"]["network_identity_private_key"],
    ))
    .expect("network identity")
}

fn discovery_hash_hex() -> String {
    case("plain")["record"]["discovery_hash"].as_str().expect("discovery hash").to_string()
}

fn unix_now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after the epoch").as_secs_f64()
}

/// A transport with discovery storage under a temp root and a `TcpServer` on loopback,
/// plus the one client stream the tests write frames on.
struct Node {
    transport: Transport,
    port: u16,
    root: tempfile::TempDir,
    stream: Option<TcpStream>,
}

impl Node {
    async fn new(policy: StampPolicy) -> Self {
        let port = free_loopback_port().await;
        let root = tempfile::tempdir().expect("storage root");
        let identity = PrivateIdentity::new_from_rand(OsRng);
        let mut config = TransportConfig::new("discovery-usage", &identity, false);
        config.set_stamp_policy(policy);
        config.set_storage_path(root.path().to_path_buf());
        let transport = Transport::new(config);
        let server = TcpServer::new(format!("127.0.0.1:{port}"), transport.iface_manager());
        transport.iface_manager().lock().await.spawn(server, TcpServer::spawn);
        Self { transport, port, root, stream: None }
    }

    async fn send(&mut self, raw: &[u8]) {
        if self.stream.is_none() {
            let deadline = Instant::now() + WAIT;
            let stream = loop {
                if let Ok(stream) = TcpStream::connect(("127.0.0.1", self.port)).await {
                    break stream;
                }
                assert!(Instant::now() < deadline, "the listener never accepted");
                tokio::time::sleep(Duration::from_millis(100)).await;
            };
            self.stream = Some(stream);
            // The accepted child interface registers a task wake after the stream is up.
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        let stream = self.stream.as_mut().expect("connected");
        stream.write_all(&Hdlc::frame(raw).expect("frame")).await.expect("write frame");
        stream.flush().await.expect("flush frame");
        tokio::time::sleep(FRAME_GAP).await;
    }

    fn records(&self) -> Vec<DiscoveredInterface> {
        InterfaceDiscoveryStore::new(self.root.path())
            .list(unix_now(), &[], Default::default())
            .expect("list discovered interfaces")
    }

    /// Waits for a record matching `predicate` and requires it to be the only one.
    async fn wait_record(
        &self,
        predicate: impl Fn(&DiscoveredInterface) -> bool,
    ) -> DiscoveredInterface {
        let deadline = Instant::now() + WAIT;
        loop {
            let records = self.records();
            if let Some(record) = records.iter().find(|record| predicate(record)) {
                assert_eq!(records.len(), 1, "exactly one record: {records:?}");
                return record.clone();
            }
            assert!(Instant::now() < deadline, "no matching record; have {records:?}");
            tokio::time::sleep(POLL).await;
        }
    }

    async fn wait_path(&self, destination: &AddressHash) {
        let deadline = Instant::now() + WAIT;
        while !self.transport.has_path(destination).await {
            assert!(Instant::now() < deadline, "the announce was never routed");
            tokio::time::sleep(POLL).await;
        }
    }

    fn discovery_dir(&self) -> std::path::PathBuf {
        self.root.path().join("discovery/interfaces")
    }
}

fn python_plain() -> (Vec<u8>, AddressHash) {
    let raw = hex_field(&case("plain")["raw"]);
    let destination = AddressHash::new_from_hex_string(
        fixture()["discovery"]["announce_packets"]["destination_hash"]
            .as_str()
            .expect("destination hash"),
    )
    .expect("destination hash hex");
    (raw, destination)
}

/// An unstamped announce of `rnstransport.<aspects>` from a fresh identity carrying `app_data`.
fn rust_announce(aspects: &str, app_data: &[u8]) -> (Vec<u8>, AddressHash) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut destination =
        SingleInputDestination::new(identity, DestinationName::new("rnstransport", aspects));
    let packet = destination.announce(OsRng, Some(app_data)).expect("announce");
    (packet.to_bytes().expect("announce bytes"), packet.destination)
}

fn format_payload(format: &str) -> (Vec<u8>, f64) {
    let formats = &fixture()["discovery"]["formats"];
    (
        hex_field(&formats[format]["payload"]),
        formats[format]["value"].as_f64().expect("format value"),
    )
}

#[tokio::test]
async fn tcp_python_announce_is_stored_at_the_python_path() {
    let mut node = Node::new(StampPolicy::python_1_6_2()).await;
    node.transport
        .start_interface_discovery(DiscoveryClientOptions::default())
        .await
        .expect("start");
    assert!(node.discovery_dir().is_dir());
    let expected = case("plain")["record"].clone();

    node.send(&python_plain().0).await;

    let record = node.wait_record(|_| true).await;
    assert!(node.discovery_dir().join(discovery_hash_hex()).is_file());
    assert_eq!(record.name, expected["name"].as_str().expect("name"));
    assert_eq!(Some(record.value), expected["value"].as_f64());
    assert_eq!(record.network_id, expected["network_id"].as_str().expect("network id"));
    assert_eq!(record.transport_id, expected["transport_id"].as_str().expect("transport id"));
    assert_eq!(record.port.map(u64::from), expected["port"].as_u64());
    assert_eq!(Some(u64::from(record.hops)), expected["hops"].as_u64());
    assert_eq!(record.heard_count, 0);
    assert!(node.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn off_until_started_and_no_backfill_on_start() {
    let mut node = Node::new(StampPolicy::python_1_6_2()).await;
    assert!(!node.transport.stop_interface_discovery().await, "stop before any start");
    let (raw, destination) = python_plain();

    node.send(&raw).await;
    node.wait_path(&destination).await;
    tokio::time::sleep(SETTLE).await;
    assert!(!node.root.path().join("discovery").exists());

    node.transport.start_interface_discovery(Default::default()).await.expect("start");
    tokio::time::sleep(SETTLE).await;
    assert!(node.records().is_empty(), "an announce heard before the start is not stored");
    assert!(node.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn legacy_workblock_accepted_and_required_value_is_enforced() {
    let mut node = Node::new(StampPolicy::python_1_6_2().enforce(false)).await;
    let (unexpanded, unexpanded_value) = format_payload("unexpanded");
    let (legacy, legacy_value) = format_payload("legacy");
    assert!(unexpanded_value < 17.0 && legacy_value >= 17.0, "17 tells the formats apart");
    let options = DiscoveryClientOptions::default().with_required_value(17.0);
    node.transport.start_interface_discovery(options).await.expect("start");

    node.send(&rust_announce("discovery.interface", &unexpanded).0).await;
    node.send(&rust_announce("discovery.interface", &legacy).0).await;

    let record = node.wait_record(|_| true).await;
    assert_eq!(record.value, legacy_value);
    assert_eq!(record.heard_count, 0, "the below-value unexpanded announce is not stored");
}

#[tokio::test]
async fn required_value_boundary_and_defaults() {
    for value in [0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let options = DiscoveryClientOptions::default().with_required_value(value);
        assert_eq!(options.required_value(), 16.0, "required value {value}");
    }
    assert_eq!(DiscoveryClientOptions::default().required_value(), 16.0);
    let exact = case("plain")["record"]["value"].as_f64().expect("plain value");
    let mut node = Node::new(StampPolicy::python_1_6_2()).await;
    let options = DiscoveryClientOptions::default().with_required_value(exact);
    node.transport.start_interface_discovery(options).await.expect("start");

    node.send(&python_plain().0).await;

    assert_eq!(node.wait_record(|_| true).await.value, exact);
}

#[tokio::test]
async fn listed_source_is_stored() {
    let mut node = Node::new(StampPolicy::python_1_6_2()).await;
    let options = DiscoveryClientOptions::default()
        .with_sources([AddressHash::new([0x42; 16]), *network_identity().address_hash()]);
    assert_eq!(options.sources().len(), 2);
    node.transport.start_interface_discovery(options).await.expect("start");

    node.send(&python_plain().0).await;

    node.wait_record(|_| true).await;
}

// The fixture's encrypted case re-announces the plain case's destination at the same hop
// count and emission time, which updates no path and so is not published again, as in
// `RNS/Transport.py`; its payload arrives from another announcer instead.
#[tokio::test]
async fn second_sighting_updates_one_record() {
    let mut node = Node::new(StampPolicy::python_1_6_2().enforce(false)).await;
    assert!(node.transport.set_network_identity(network_identity()).await);
    node.transport.start_interface_discovery(Default::default()).await.expect("start");
    node.send(&python_plain().0).await;
    let first = node.wait_record(|_| true).await;

    let encrypted = hex_field(&case("encrypted")["app_data"]);
    node.send(&rust_announce("discovery.interface", &encrypted).0).await;

    let second = node.wait_record(|record| record.heard_count == 1).await;
    assert_eq!(second.discovered, first.discovered);
    assert!(second.last_heard >= first.last_heard);
}

#[tokio::test]
async fn second_sighting_from_another_announcer_updates_one_record() {
    let mut node = Node::new(StampPolicy::python_1_6_2().enforce(false)).await;
    node.transport.start_interface_discovery(Default::default()).await.expect("start");
    let (unexpanded, _) = format_payload("unexpanded");
    let (legacy, legacy_value) = format_payload("legacy");

    node.send(&rust_announce("discovery.interface", &unexpanded).0).await;
    let first = node.wait_record(|_| true).await;
    node.send(&rust_announce("discovery.interface", &legacy).0).await;

    let second = node.wait_record(|record| record.heard_count == 1).await;
    assert_eq!(second.discovered, first.discovered);
    assert_eq!(second.value, legacy_value);
}

#[tokio::test]
async fn failed_start_then_restart_with_new_options() {
    let mut node = Node::new(StampPolicy::python_1_6_2()).await;
    let file_root = node.root.path().join("not-a-dir");
    std::fs::write(&file_root, b"x").expect("write a file where storage should be");
    let bad = DiscoveryClientOptions::default().with_storage_path(&file_root);
    assert!(matches!(
        node.transport.start_interface_discovery(bad).await,
        Err(DiscoveryStartError::Storage(_))
    ));
    assert!(!node.transport.stop_interface_discovery().await, "a failed start left a worker");
    let deny = DiscoveryClientOptions::default().with_sources([AddressHash::new([0x42; 16])]);
    node.transport.start_interface_discovery(deny).await.expect("start deny");
    assert!(node.transport.stop_interface_discovery().await);

    node.transport.start_interface_discovery(Default::default()).await.expect("restart");
    node.send(&python_plain().0).await;

    node.wait_record(|_| true).await;
}

/// Bodies built from a valid discovery payload, truncated, bit-flipped or flagged
/// encrypted with no network identity set, from a fixed xorshift seed.
fn hostile_bodies(payload: &[u8]) -> Vec<Vec<u8>> {
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut bodies = vec![vec![], vec![0x01], vec![0x02], vec![0xff; 300]];
    let len = payload.len() as u64;
    for round in 0..30 {
        let mut body = payload.to_vec();
        match round % 3 {
            0 => body.truncate((next() % len) as usize),
            1 => {
                let at = (next() % len) as usize;
                body[at] ^= next().to_le_bytes()[0] | 1;
            }
            _ => body[0] = 0x01,
        }
        bodies.push(body);
    }
    bodies
}

#[tokio::test]
async fn hostile_burst_then_valid_announce_is_still_stored() {
    let node = Node::new(StampPolicy::python_1_6_2().enforce(false)).await;
    // Ingress control off, so the whole burst reaches the announce stream.
    let channel = {
        let manager = node.transport.iface_manager();
        let mut manager = manager.lock().await;
        let channel = manager.new_channel(64);
        let config = InterfaceSharedConfig { ingress_control: Some(false), ..Default::default() };
        assert!(manager.set_shared_config(*channel.address(), config));
        channel
    };
    let iface = *channel.address();
    let (rx, _tx) = channel.split();
    let inject = |raw: Vec<u8>| {
        let rx = rx.clone();
        async move {
            let packet = Packet::from_bytes(&raw).expect("announce packet");
            rx.send(RxMessage { address: iface, packet, source: Default::default() })
                .await
                .expect("inject into the interface");
        }
    };
    let mut events = node.transport.recv_announces().await;
    node.transport.start_interface_discovery(Default::default()).await.expect("start");
    let (payload, _) = format_payload("unexpanded");

    for body in hostile_bodies(&payload) {
        inject(rust_announce("discovery.interface", &body).0).await;
    }
    let (plain, plain_destination) = python_plain();
    inject(plain).await;

    let deadline = Instant::now() + WAIT;
    loop {
        assert!(Instant::now() < deadline, "the transport did not publish the plain announce");
        match tokio::time::timeout(POLL, events.recv()).await {
            Ok(Ok(event))
                if event.destination.lock().await.desc.address_hash == plain_destination =>
            {
                break;
            }
            Ok(Err(tokio::sync::broadcast::error::RecvError::Closed)) => {
                panic!("announce channel closed")
            }
            _ => {}
        }
    }
    let network_id =
        case("plain")["record"]["network_id"].as_str().expect("network id").to_string();
    node.wait_record(|record| record.network_id == network_id).await;
    assert!(node.transport.stop_interface_discovery().await, "the worker stopped during the burst");
}
