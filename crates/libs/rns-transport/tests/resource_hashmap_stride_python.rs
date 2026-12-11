//! Resources traded both ways with a pinned Python RNS 1.6.2 peer over links held to a
//! small MTU. Python places every hashmap update at `segment * HASHMAP_MAX_LEN` with the
//! fixed 74 (`RNS/Resource.py:500-507`), so a sender that cuts its hashmap at any other
//! stride makes a Python receiver index past its hashmap.
//!
//! At 420 bytes a stride derived from the link MDU comes out at 54, and the 403-byte
//! packet a full 74-hash update needs still fits, so a multi-segment resource can cross.
//! At 300 bytes neither the advertisement's hashmap nor a full update fits, but the one
//! update a resource of up to 46 parts needs does, so a single-segment resource crosses
//! with its whole hashmap in that update.
//!
//! The remaining cases walk the edges of that rule: the smallest link a full 74-hash
//! update fits (403 bytes), a resource of exactly 74 and of 75 parts, the most parts a
//! 300-byte link still carries in one update, and the 500-byte default link, where the
//! advertisement holds a full first segment (`RNS/Resource.py:1373-1379`).

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::tcp_client::TcpClient;
use rns_transport::rand_core::{OsRng, RngCore};
use rns_transport::resource::{ResourceEvent, ResourceEventKind, HASHMAP_MAX_LEN};
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::{Transport, TransportConfig};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::mpsc;
use tokio::time::timeout;

#[path = "support/await_activated.rs"]
mod await_activated;
use await_activated::await_activated;
#[path = "support/free_loopback_port.rs"]
mod free_loopback_port;
use free_loopback_port::free_loopback_port;
#[path = "support/learn_announce.rs"]
mod learn_announce;
use learn_announce::learn_announce;

const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
const STEP: Duration = Duration::from_secs(30);
const TRANSFER: Duration = Duration::from_secs(90);
const STOP_WAIT: Duration = Duration::from_secs(10);
const MAP_HASH_LEN: u64 = 4;

fn pinned_python_repo() -> String {
    let python_repo = std::env::var("RETICULUM_PY_REPO")
        .expect("set RETICULUM_PY_REPO to the pinned Python Reticulum checkout");
    let revision = Command::new("git")
        .args(["-C", &python_repo, "rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {python_repo}");
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED_RETICULUM);
    python_repo
}

fn sha256_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

/// The Python peer process and the JSON events it prints, one per stdout line.
struct PythonPeer {
    child: Child,
    stdin: Option<ChildStdin>,
    events: mpsc::UnboundedReceiver<Value>,
    seen: Vec<Value>,
    _config: tempfile::TempDir,
}

impl PythonPeer {
    fn spawn(python_repo: &str, port: u16, resource_size: usize) -> Self {
        let config = tempfile::tempdir().expect("a config directory");
        let script =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/pinned_resource_peer.py");
        let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
        let mut child = Command::new(python)
            .arg("-u")
            .arg(script)
            .arg("--config-dir")
            .arg(PathBuf::from(config.path()))
            .arg("--port")
            .arg(port.to_string())
            .arg("--resource-size")
            .arg(resource_size.to_string())
            .env("PYTHONPATH", python_repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn the pinned Python resource peer");
        let stdout = child.stdout.take().expect("piped stdout");
        let (tx, events) = mpsc::unbounded_channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                match serde_json::from_str::<Value>(&line) {
                    Ok(event) => {
                        eprintln!("python event: {line}");
                        if tx.send(event).is_err() {
                            break;
                        }
                    }
                    Err(_) => eprintln!("python stdout: {line}"),
                }
            }
        });
        let stdin = child.stdin.take();
        Self { child, stdin, events, seen: Vec::new(), _config: config }
    }

    /// The first `kind` event within `within`, keeping the others for later calls.
    async fn wait_for(&mut self, kind: &str, within: Duration) -> Option<Value> {
        if let Some(index) = self.seen.iter().position(|event| event["event"] == kind) {
            return Some(self.seen.remove(index));
        }
        let deadline = Instant::now() + within;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match timeout(left, self.events.recv()).await {
                Ok(Some(event)) if event["event"] == kind => return Some(event),
                Ok(Some(event)) => self.seen.push(event),
                Ok(None) | Err(_) => return None,
            }
        }
    }
}

impl Drop for PythonPeer {
    fn drop(&mut self) {
        drop(self.stdin.take());
        if let Err(error) = self.child.kill() {
            eprintln!("could not kill the Python peer: {error}");
        }
        if let Err(error) = self.child.wait() {
            eprintln!("could not reap the Python peer: {error}");
        }
    }
}

/// The data of the first inbound resource completed on `link_id` within `within`.
#[deny(clippy::await_holding_invalid_type)]
async fn inbound_complete(
    events: &mut broadcast::Receiver<ResourceEvent>,
    link_id: AddressHash,
    within: Duration,
) -> Result<Vec<u8>, String> {
    let wait = async {
        loop {
            match events.recv().await {
                Ok(event) if event.link_id == link_id => match event.kind {
                    ResourceEventKind::Complete(complete) => return Ok(complete.data),
                    ResourceEventKind::InboundFailed(failure) => {
                        return Err(format!("inbound failed: {}", failure.reason))
                    }
                    _ => {}
                },
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return Err("resource event channel closed".to_string()),
            }
        }
    };
    timeout(within, wait)
        .await
        .unwrap_or_else(|_| Err(format!("no inbound resource in {within:?}")))
}

/// Python's reports of the resource it received from Rust and of the one it sent.
struct Trade {
    received: Value,
    sent: Value,
}

/// Trades a `resource_size` resource each way with the Python peer over a link held to
/// `link_mtu` and checks both arrive intact.
async fn trade_both_ways_with_pinned_python(link_mtu: usize, resource_size: usize) -> Trade {
    let python_repo = pinned_python_repo();
    let port = free_loopback_port().await;
    let mut peer = PythonPeer::spawn(&python_repo, port, resource_size);
    let ready = peer.wait_for("ready", STEP).await.expect("the Python peer starts");
    assert_eq!(ready["version"], "1.6.2");
    assert_eq!(ready["hashmap_max_len"].as_u64(), Some(HASHMAP_MAX_LEN as u64));
    let destination =
        AddressHash::new_from_hex_string(ready["destination"].as_str().expect("hash"))
            .expect("a destination hash");

    // The peer stamps its announces at value 0 to skip a slow grind; every other stamp
    // stays at the 1.6.2 defaults.
    let policy = StampPolicy::python_1_6_2().with_destination_cost(0.0).expect("a valid cost");
    let mut config =
        TransportConfig::new("stride-python", &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let mut announces = transport.recv_announces().await;
    let mut resources = transport.resource_events();
    let mut link_events = transport.out_link_events();
    let client = TcpClient::new(format!("127.0.0.1:{port}")).with_mtu(link_mtu);
    transport.iface_manager().lock().await.spawn(client, TcpClient::spawn);

    let announce = learn_announce("the Python peer", &mut announces, &destination, STEP).await;
    let desc = announce.destination.lock().await.desc;
    let link = transport.link(desc).await.expect("a link request is sent");
    let link_id = *link.lock().await.id();
    await_activated(&mut link_events, link_id, "the link to the Python peer", STEP).await;
    assert_eq!(link.lock().await.link_mtu(), link_mtu);
    let python_link = peer.wait_for("link", STEP).await.expect("Python reports the link");
    assert_eq!(python_link["mtu"].as_u64(), Some(link_mtu as u64));

    let sending = peer.wait_for("sending", STEP).await.expect("Python sends its resource");
    let python_to_rust =
        inbound_complete(&mut resources, link_id, TRANSFER).await.and_then(|data| {
            if sha256_hex(&data) == sending["sha256"] {
                Ok(())
            } else {
                Err(format!("{} bytes that differ from what Python sent", data.len()))
            }
        });

    let mut payload = vec![0u8; resource_size];
    OsRng.fill_bytes(&mut payload);
    transport
        .send_resource(&link_id, payload.clone(), None)
        .await
        .expect("the resource is advertised");
    let rust_to_python = match peer.wait_for("received", TRANSFER).await {
        Some(received) if received["sha256"] == sha256_hex(&payload) => Ok(received),
        Some(received) => Err(format!("Python concluded {received}")),
        None => Err(format!("Python concluded nothing in {TRANSFER:?}")),
    };

    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
    assert_eq!(python_to_rust, Ok(()), "Python to Rust at MTU {link_mtu}");
    let received =
        rust_to_python.unwrap_or_else(|error| panic!("Rust to Python at MTU {link_mtu}: {error}"));
    Trade { received, sent: sending }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_multi_segment_resource_crosses_a_420_byte_link_both_ways_with_pinned_python() {
    // About 107 of the 384-byte parts a 420-byte link carries, so past the first segment.
    let trade = trade_both_ways_with_pinned_python(420, 40 * 1024).await;
    assert!(trade.received["parts"].as_u64() > Some(HASHMAP_MAX_LEN as u64), "{}", trade.received);
    assert!(trade.sent["parts"].as_u64() > Some(HASHMAP_MAX_LEN as u64), "{}", trade.sent);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_single_segment_resource_crosses_a_300_byte_link_both_ways_with_pinned_python() {
    // About 32 of the 264-byte parts a 300-byte link carries.
    let trade = trade_both_ways_with_pinned_python(300, 8 * 1024).await;
    assert!(trade.received["parts"].as_u64() <= Some(46), "{}", trade.received);
    assert!(trade.sent["parts"].as_u64() <= Some(46), "{}", trade.sent);
    assert_eq!(trade.received["advert_m_len"].as_u64(), Some(0), "{}", trade.received);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_multi_segment_resource_crosses_the_smallest_link_a_full_update_fits() {
    // 367-byte parts on a 403-byte link: about 112 parts, two segments.
    let trade = trade_both_ways_with_pinned_python(403, 40 * 1024).await;
    assert!(trade.received["parts"].as_u64() > Some(HASHMAP_MAX_LEN as u64), "{}", trade.received);
    assert!(trade.sent["parts"].as_u64() > Some(HASHMAP_MAX_LEN as u64), "{}", trade.sent);
    assert_eq!(trade.received["advert_m_len"].as_u64(), Some(0), "{}", trade.received);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn exactly_one_and_one_past_a_full_segment_cross_a_420_byte_link() {
    // 384-byte parts: 28_300 bytes encrypt to 74 parts, 28_400 to 75.
    for (size, parts) in [(28_300usize, 74u64), (28_400, 75)] {
        let trade = trade_both_ways_with_pinned_python(420, size).await;
        assert_eq!(trade.received["parts"].as_u64(), Some(parts), "{}", trade.received);
        assert_eq!(trade.sent["parts"].as_u64(), Some(parts), "{}", trade.sent);
        assert_eq!(trade.received["advert_m_len"].as_u64(), Some(0), "{}", trade.received);
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn the_largest_single_update_resource_crosses_a_300_byte_link() {
    // 264-byte parts: 12_000 bytes encrypt to 46 parts, the most one update carries.
    let trade = trade_both_ways_with_pinned_python(300, 12_000).await;
    assert_eq!(trade.received["parts"].as_u64(), Some(46), "{}", trade.received);
    assert_eq!(trade.sent["parts"].as_u64(), Some(46), "{}", trade.sent);
    assert_eq!(trade.received["advert_m_len"].as_u64(), Some(0), "{}", trade.received);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_default_link_advertises_a_full_first_segment() {
    // 464-byte parts on a 500-byte link: about 89 parts, and a 74-hash advert fits.
    let trade = trade_both_ways_with_pinned_python(500, 40 * 1024).await;
    assert!(trade.received["parts"].as_u64() > Some(HASHMAP_MAX_LEN as u64), "{}", trade.received);
    assert!(trade.sent["parts"].as_u64() > Some(HASHMAP_MAX_LEN as u64), "{}", trade.sent);
    assert_eq!(
        trade.received["advert_m_len"].as_u64(),
        Some(HASHMAP_MAX_LEN as u64 * MAP_HASH_LEN),
        "{}",
        trade.received
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_resource_of_four_segments_crosses_a_420_byte_link_both_ways() {
    // 384-byte parts: 100 KiB is about 267 parts, so updates land at segments 1, 2 and 3.
    let trade = trade_both_ways_with_pinned_python(420, 100 * 1024).await;
    assert!(
        trade.received["parts"].as_u64() > Some(3 * HASHMAP_MAX_LEN as u64),
        "{}",
        trade.received
    );
    assert!(trade.sent["parts"].as_u64() > Some(3 * HASHMAP_MAX_LEN as u64), "{}", trade.sent);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_multi_segment_resource_crosses_a_link_larger_than_the_default_both_ways() {
    // On a 1200-byte link the MDU-derived stride would exceed 74; the fixed stride must hold
    // and the advertisement carries exactly one full 74-hash segment.
    let trade = trade_both_ways_with_pinned_python(1200, 200 * 1024).await;
    assert!(
        trade.received["parts"].as_u64() > Some(2 * HASHMAP_MAX_LEN as u64),
        "{}",
        trade.received
    );
    assert!(trade.sent["parts"].as_u64() > Some(2 * HASHMAP_MAX_LEN as u64), "{}", trade.sent);
    assert_eq!(
        trade.received["advert_m_len"].as_u64(),
        Some(HASHMAP_MAX_LEN as u64 * MAP_HASH_LEN),
        "{}",
        trade.received
    );
}
