//! Received RNS 1.6.2 announce stamps exercised from outside the crate, through the
//! public API only.
//!
//! - over real TCP, a listener under an enforcing policy learns only the Python 1.6.2
//!   stamped announces (app data stripped back to what was signed, link cost recorded) and
//!   drops the unstamped, understamped, extended-flag and over-cap ones, then still learns
//!   the valid stamped announce sent after them on the same stream
//!   (`RNS/Identity.py:891-897`);
//! - the same bytes under a non-enforcing policy are all learned: unstamped app data
//!   unchanged, an insufficient or unknown-format block left exactly as signed
//!   (`RNS/Identity.py:875-877`);
//! - the signature covers the stamp block: a tampered stamp byte fails validation;
//! - the known-format rule is `0xC1`, any flags byte, a 14-byte stamp, a link cost at or
//!   below the cap with the high bit of its last byte clear; at required cost 0.0 every
//!   known-format block is stripped, anything else is left as signed;
//! - short and hostile app data tails never panic the validator.

use std::time::Duration;

use rns_transport::destination::{
    AnnounceStampStatus, DestinationAnnounce, DestinationName, SingleInputDestination,
};
use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::hdlc::Hdlc;
use rns_transport::iface::tcp_server::TcpServer;
use rns_transport::packet::Packet;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::{AnnounceEvent, Transport, TransportConfig};
use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::time::timeout;

#[path = "support/free_loopback_port.rs"]
mod free_loopback_port;
use free_loopback_port::free_loopback_port;

const LEARN: Duration = Duration::from_secs(10);
const DROP_WINDOW: Duration = Duration::from_secs(3);

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json"))
        .expect("reference fixture")
}

/// A fixture hex field; `null` (Python's `None`) reads as no bytes.
fn hex_field(value: &Value) -> Vec<u8> {
    match value {
        Value::Null => Vec::new(),
        Value::String(text) => hex::decode(text).expect("hex"),
        other => panic!("expected null or a hex string, got {other}"),
    }
}

fn case<'a>(fixture: &'a Value, name: &str) -> &'a Value {
    fixture["announce"]["cases"]
        .as_array()
        .expect("announce cases")
        .iter()
        .find(|case| case["name"] == name)
        .unwrap_or_else(|| panic!("no announce case {name}"))
}

async fn listener(policy: StampPolicy) -> (Transport, u16) {
    let port = free_loopback_port().await;
    let mut config =
        TransportConfig::new("stamp-receive-probe", &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let server = TcpServer::new(format!("127.0.0.1:{port}"), transport.iface_manager());
    transport.iface_manager().lock().await.spawn(server, TcpServer::spawn);
    (transport, port)
}

async fn send_raw(port: u16, raw: &[u8]) -> tokio::net::TcpStream {
    let mut stream = None;
    for _ in 0..50 {
        if let Ok(connected) = tokio::net::TcpStream::connect(("127.0.0.1", port)).await {
            stream = Some(connected);
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let mut stream = stream.expect("connect to the listener");
    // Let the listener register the accepted child before the frame arrives.
    tokio::time::sleep(Duration::from_millis(300)).await;
    write_frame(&mut stream, raw).await;
    stream
}

async fn write_frame(stream: &mut tokio::net::TcpStream, raw: &[u8]) {
    stream.write_all(&Hdlc::frame(raw).expect("frame")).await.expect("write frame");
    stream.flush().await.expect("flush");
}

async fn announce_for(
    announces: &mut broadcast::Receiver<AnnounceEvent>,
    hash: &AddressHash,
    within: Duration,
) -> Option<AnnounceEvent> {
    timeout(within, async {
        loop {
            match announces.recv().await {
                Ok(event) => {
                    if event.destination.lock().await.desc.address_hash == *hash {
                        return event;
                    }
                }
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => panic!("announce channel closed"),
            }
        }
    })
    .await
    .ok()
}

/// Feeds one Python 1.6.2 fixture announce to a fresh listener over TCP.
async fn feed(
    policy: StampPolicy,
    name: &str,
    within: Duration,
) -> (Option<AnnounceEvent>, Option<f64>) {
    let fixture = fixture();
    let hash = AddressHash::new_from_hex_string(
        fixture["announce"]["destination_hash"].as_str().expect("destination_hash"),
    )
    .expect("destination hash hex");
    let (transport, port) = listener(policy).await;
    let mut announces = transport.recv_announces().await;
    let _stream = send_raw(port, &hex_field(&case(&fixture, name)["raw"])).await;
    let event = announce_for(&mut announces, &hash, within).await;
    let cost = transport.remote_link_cost(&hash).await;
    (event, cost)
}

#[tokio::test]
async fn enforcing_listener_learns_python_stamped_announces_stripped_over_tcp() {
    // Harness control: an unstamped Rust announce is learned by a disabled policy.
    let packet = signed_announce(b"control");
    let info = DestinationAnnounce::validate(&packet).expect("control validates");
    let hash = info.destination.desc.address_hash;
    let (transport, port) = listener(StampPolicy::disabled()).await;
    let mut announces = transport.recv_announces().await;
    let _stream = send_raw(port, &packet.to_bytes().expect("bytes")).await;
    assert!(announce_for(&mut announces, &hash, LEARN).await.is_some(), "harness control");

    let fixture = fixture();
    let lr_cost = fixture["announce"]["lr_cost"].as_f64().expect("lr_cost");
    for name in ["stamped", "stamped-no-app-data", "lxmf-msgpack"] {
        let (event, cost) = feed(StampPolicy::python_1_6_2(), name, LEARN).await;
        let event = event.unwrap_or_else(|| panic!("{name}: stamped announce not learned"));
        assert_eq!(
            event.app_data.as_slice(),
            hex_field(&case(&fixture, name)["app_data"]).as_slice(),
            "{name}: app data stripped back to the original"
        );
        assert_eq!(cost, Some(lr_cost), "{name}: announced link cost recorded");
    }
}

#[tokio::test]
async fn enforcing_listener_drops_unstamped_and_invalid_announces_over_tcp() {
    let fixture = fixture();
    let hash = AddressHash::new_from_hex_string(
        fixture["announce"]["destination_hash"].as_str().expect("destination_hash"),
    )
    .expect("destination hash hex");
    let stamped = hex_field(&case(&fixture, "stamped")["raw"]);
    for name in ["unstamped", "understamped", "extended-flag", "over-cap"] {
        let (transport, port) = listener(StampPolicy::python_1_6_2()).await;
        let mut announces = transport.recv_announces().await;
        let mut stream = send_raw(port, &hex_field(&case(&fixture, name)["raw"])).await;
        assert!(
            announce_for(&mut announces, &hash, DROP_WINDOW).await.is_none(),
            "{name}: dropped under enforcement"
        );
        assert_eq!(
            transport.remote_link_cost(&hash).await,
            None,
            "{name}: no link cost for a dropped announce"
        );

        write_frame(&mut stream, &stamped).await;
        assert!(
            announce_for(&mut announces, &hash, LEARN).await.is_some(),
            "{name}: the valid stamped announce after the drop is learned"
        );
    }
}

#[tokio::test]
async fn non_enforcing_listener_keeps_unstamped_and_invalid_app_data_as_signed() {
    let fixture = fixture();
    for policy in [StampPolicy::python_1_6_2().enforce(false), StampPolicy::disabled()] {
        for name in ["unstamped", "understamped", "extended-flag", "over-cap"] {
            let (event, cost) = feed(policy.clone(), name, LEARN).await;
            let event = event.unwrap_or_else(|| panic!("{name}: learned without enforcement"));
            let case = case(&fixture, name);
            // `data` is the whole signed announce body; its tail is the app data as signed.
            assert!(
                hex_field(&case["data"]).ends_with(event.app_data.as_slice()),
                "{name}: app data exactly as signed"
            );
            assert_eq!(
                event.app_data.as_slice(),
                hex_field(&case["python_unenforced"]["app_data"]).as_slice(),
                "{name}: app data as Python hands it on"
            );
            assert_eq!(cost, None, "{name}: no valid stamp, no link cost");
        }
    }
}

#[test]
fn a_tampered_stamp_byte_fails_the_signature() {
    let fixture = fixture();
    let raw = hex_field(&case(&fixture, "stamped")["raw"]);
    let ext_start = raw.len() - 18;
    for offset in [0, 1, 2, 15, 16, 17] {
        let mut tampered = raw.clone();
        tampered[ext_start + offset] ^= 0x01;
        let packet = Packet::from_bytes(&tampered).expect("still a packet");
        assert!(
            DestinationAnnounce::validate_with_cost(&packet, Some(0.0)).is_err(),
            "ext byte {offset} flipped must fail validation"
        );
    }
}

fn signed_announce(app_data: &[u8]) -> Packet {
    let mut destination = SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("probe", "stamp-ext"),
    );
    let packet = destination.announce(OsRng, Some(app_data)).expect("announce");
    // Round trip through the wire form, as a receiver sees it.
    Packet::from_bytes(&packet.to_bytes().expect("serialize")).expect("parse")
}

fn ext(flags: u8, frac: u8, int: u8) -> Vec<u8> {
    let mut block = vec![0xC1, flags];
    block.extend_from_slice(&[0x5a; 14]);
    block.extend_from_slice(&[frac, int]);
    block
}

#[test]
fn known_format_rule_decides_the_strip_at_cost_zero() {
    let prefix = b"probe app data".to_vec();
    // (flags, frac, int, known format, link cost)
    let cases: [(u8, u8, u8, bool, f64); 6] = [
        (0x00, 0x00, 0x00, true, 0.0),
        (0xFF, 0x80, 0x0C, true, 12.5),
        (0x00, 0x00, 100, true, 100.0),
        (0x00, 0x01, 100, false, 0.0),
        (0x00, 0x00, 101, false, 0.0),
        (0x00, 0x00, 0x80, false, 0.0),
    ];
    for (flags, frac, int, known, lr_cost) in cases {
        let block = ext(flags, frac, int);
        let signed = [prefix.clone(), block].concat();
        let packet = signed_announce(&signed);
        let info = DestinationAnnounce::validate_with_cost(&packet, Some(0.0))
            .unwrap_or_else(|err| panic!("{flags:#x}/{frac}/{int}: {err:?}"));
        if known {
            assert_eq!(info.stamp_status(), AnnounceStampStatus::Valid, "{flags:#x}/{frac}/{int}");
            assert_eq!(info.app_data, prefix.as_slice(), "{flags:#x}/{frac}/{int} stripped");
            assert_eq!(info.link_cost, Some(lr_cost), "{flags:#x}/{frac}/{int} link cost");
        } else {
            assert_eq!(
                info.stamp_status(),
                AnnounceStampStatus::Unstamped,
                "{flags:#x}/{frac}/{int}"
            );
            assert_eq!(info.app_data, signed.as_slice(), "{flags:#x}/{frac}/{int} as signed");
            assert_eq!(info.link_cost, None, "{flags:#x}/{frac}/{int}");
        }
    }
}

#[test]
fn a_rust_signed_random_stamp_is_insufficient_at_the_default_cost_and_kept() {
    let signed = [b"x".to_vec(), ext(0, 0, 12)].concat();
    let packet = signed_announce(&signed);
    let info = DestinationAnnounce::validate(&packet).expect("validates");
    match info.stamp_status() {
        AnnounceStampStatus::Insufficient(value) => {
            assert_eq!(info.stamp_value, Some(value));
            assert!(value < 23.5, "a fixed filler stamp is below 23.5 ({value})");
        }
        other => panic!("expected Insufficient, got {other:?}"),
    }
    assert_eq!(info.app_data, signed.as_slice(), "an insufficient block stays");
    assert_eq!(info.link_cost, None);
}

#[test]
fn short_and_hostile_tails_never_panic() {
    for len in 0..=20usize {
        for fill in [0x00u8, 0xC1, 0xFF] {
            let mut data = vec![fill; len];
            if let Some(first) = data.first_mut() {
                *first = 0xC1;
            }
            let packet = signed_announce(&data);
            for cost in [None, Some(0.0), Some(23.5), Some(256.0)] {
                if let Ok(info) = DestinationAnnounce::validate_with_cost(&packet, cost) {
                    let stripped = info.stamp_status() == AnnounceStampStatus::Valid;
                    assert!(
                        stripped || info.app_data == data.as_slice(),
                        "len {len} fill {fill:#x}: not stripped means as signed"
                    );
                    if len < 18 {
                        assert_ne!(info.stamp_status(), AnnounceStampStatus::Valid, "len {len}");
                    }
                }
            }
        }
    }
}

/// Polls `remote_link_cost` until it equals `want` or the window closes.
async fn link_cost_becomes(
    transport: &Transport,
    hash: &AddressHash,
    want: Option<f64>,
) -> Option<f64> {
    let mut seen = transport.remote_link_cost(hash).await;
    for _ in 0..100 {
        if seen == want {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        seen = transport.remote_link_cost(hash).await;
    }
    seen
}

#[tokio::test]
async fn a_later_unstamped_announce_and_deregister_clear_the_link_cost() {
    // Cost 0.0 accepts any known-format block, so a Rust-signed block is a valid stamp.
    let policy =
        StampPolicy::python_1_6_2().enforce(false).with_destination_cost(0.0).expect("cost 0.0");
    let (transport, port) = listener(policy).await;
    let mut destination = SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("probe", "link-cost-life"),
    );
    let hash = destination.desc.address_hash;
    let stamped = [b"a".to_vec(), ext(0, 0x80, 12)].concat();
    let packet = destination.announce(OsRng, Some(&stamped)).expect("announce");
    let stream = send_raw(port, &packet.to_bytes().expect("bytes")).await;
    assert_eq!(link_cost_becomes(&transport, &hash, Some(12.5)).await, Some(12.5), "recorded");

    // Python's announce timebase is whole seconds; a later emission must be newer.
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    let packet = destination.announce(OsRng, Some(b"plain")).expect("announce");
    let mut stream = stream;
    write_frame(&mut stream, &packet.to_bytes().expect("bytes")).await;
    assert_eq!(
        link_cost_becomes(&transport, &hash, None).await,
        None,
        "an accepted unstamped announce clears the link cost (RNS/Identity.py:109-124)"
    );

    tokio::time::sleep(Duration::from_millis(1_100)).await;
    let packet = destination.announce(OsRng, Some(&stamped)).expect("announce");
    write_frame(&mut stream, &packet.to_bytes().expect("bytes")).await;
    assert_eq!(link_cost_becomes(&transport, &hash, Some(12.5)).await, Some(12.5), "re-recorded");
    transport.deregister_destination(&hash).await;
    assert_eq!(transport.remote_link_cost(&hash).await, None, "deregister forgets the cost");
    assert!(transport.has_path(&hash).await, "the path itself outlives deregister");
}

const PYTHON_ANNOUNCER: &str = r#"
import os, sys, time, RNS
port = int(sys.argv[1]); cfg = sys.argv[2]
RNS.Transport.DESTINATION_VALUE = 8.0
open(os.path.join(cfg, "config"), "w").write(f"""
[reticulum]
  enable_transport = False
  share_instance = No
[logging]
  loglevel = 2
[interfaces]
  [[rust]]
    type = TCPClientInterface
    enabled = yes
    target_host = 127.0.0.1
    target_port = {port}
""")
RNS.Reticulum(configdir=cfg)
ident = RNS.Identity()
d = RNS.Destination(ident, RNS.Destination.IN, RNS.Destination.SINGLE, "probe", "live")
d.set_value(8.0)
d.set_link_cost(12)
print("HASH " + d.hash.hex(), flush=True)
time.sleep(1.5)
d.announce(app_data=b"live-python")
time.sleep(float(sys.argv[3]))
"#;

/// Python 1.6.2 itself grinds the stamp and announces over TCP to a Rust listener.
async fn live_python(policy: StampPolicy) -> (Option<AnnounceEvent>, Option<f64>) {
    let repo = std::env::var("RETICULUM_PY_REPO").expect("set RETICULUM_PY_REPO");
    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    let cfg = tempfile::tempdir().expect("python config dir");
    let (transport, port) = listener(policy).await;
    let mut announces = transport.recv_announces().await;
    let mut child = tokio::process::Command::new(python)
        .args(["-c", PYTHON_ANNOUNCER, &port.to_string(), cfg.path().to_str().expect("utf8"), "40"])
        .env("PYTHONPATH", &repo)
        .stdout(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn Python 1.6.2");
    let stdout = child.stdout.take().expect("stdout");
    let mut lines = tokio::io::AsyncBufReadExt::lines(tokio::io::BufReader::new(stdout));
    let hash = loop {
        let line = lines.next_line().await.expect("read python").expect("python hash line");
        if let Some(hex) = line.strip_prefix("HASH ") {
            break AddressHash::new_from_hex_string(hex.trim()).expect("hash hex");
        }
    };
    // Keep draining Python's log output so it never blocks on a full pipe.
    tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
    let event = announce_for(&mut announces, &hash, Duration::from_secs(30)).await;
    let cost = transport.remote_link_cost(&hash).await;
    child.kill().await.expect("stop the Python announcer");
    (event, cost)
}

#[tokio::test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn live_python_stamped_announce_is_learned_stripped_under_enforcement() {
    let policy = StampPolicy::python_1_6_2().with_destination_cost(8.0).expect("cost 8");
    let (event, cost) = live_python(policy).await;
    let event = event.expect("a live Python 1.6.2 stamped announce is learned");
    assert_eq!(event.app_data.as_slice(), b"live-python", "stamp block stripped");
    assert_eq!(cost, Some(12.0), "announced link cost recorded");
}

#[tokio::test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn live_python_low_value_stamp_is_dropped_at_the_default_cost() {
    // Python ground the stamp to value 8; the default 23.5 requirement drops it
    // (a value >= 23.5 by chance has odds near 2^-15).
    let (event, cost) = live_python(StampPolicy::python_1_6_2()).await;
    assert!(event.is_none(), "an understamped live announce is dropped");
    assert_eq!(cost, None);
}
