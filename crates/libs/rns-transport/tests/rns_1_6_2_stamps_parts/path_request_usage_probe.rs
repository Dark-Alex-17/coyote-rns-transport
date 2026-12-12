//! Usage-pattern probe of RNS 1.6.2 stamped path requests, black-box over a raw loopback
//! TCP peer, with expectations taken from Python 1.6.2 (`RNS/Transport.py:2172-2232`,
//! `:3919-3945`, `:4191-4265` @1.6.2) rather than from the Rust implementation.
//!
//! Emission: `Transport::request_path` under an emitting policy returns at once with a
//! trace that only matched the client and its stamped path request worker writes
//! `destination | own identity hash | tag | 0xC1 0x00 | stamp(14)` with no header
//! transport field on a non-transport instance; with emission off it writes the 48-byte
//! body. A grind past `pr_stamp_timeout` sends nothing. Ingress: only 32/48/64 bytes are
//! taken whatever the policy; an enforcing receiver needs a 0xC1 block whose stamp is
//! valid at `pr_cost` for that destination and tag (flags unchecked), a lenient one does
//! not. Every test stays answerable afterwards, so malformed peer input never kills the
//! interface. Stamps are ground at `PROBE_COST` rather than 15.8 to keep the probe fast.

use std::time::{Duration, Instant};

use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::packet::{HeaderType, Packet, PacketType};
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{
    generate_stamp, GrindOptions, PathRequestStampExt, StampLength, StampPolicy,
    PATH_REQUEST_EXT_MARKER, PATH_REQUEST_LENGTH, PATH_REQUEST_STAMPED_LENGTH,
};
use rns_transport::transport::{Transport, TransportConfig};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

use super::accept_within::accept_within;
use super::path_request_ingress::{
    answered_of, answering_transport, path_responses_to, read_until, request_with_data,
    ANSWER_DEADLINE, QUEUED_ON_ONE_IFACE,
};
use super::spawn_plain_client::spawn_plain_client;
use super::wait_until::wait_until;
use super::{found, SAFETY_DEADLINE, UNREACHABLE_COST};

const RECONNECT_WAIT: Duration = Duration::from_secs(60);
const STOP_WAIT: Duration = Duration::from_secs(10);
/// High enough that a corrupted stamp almost never still validates, low enough to grind
/// in a few hundred hashes.
const PROBE_COST: f64 = 8.0;

fn probe_policy() -> StampPolicy {
    StampPolicy::python_1_6_2()
        .with_pr_value(PROBE_COST)
        .and_then(|policy| policy.with_pr_cost(PROBE_COST))
        .expect("the probe cost is in range")
}

/// A transport on `policy`, its plain client connected to a raw loopback listener.
#[deny(clippy::await_holding_invalid_type)]
async fn requesting_transport(
    name: &str,
    policy: StampPolicy,
) -> (Transport, PrivateIdentity, TcpStream) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new(name, &identity, false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a loopback listener binds");
    let endpoint = listener.local_addr().expect("the listener has an address");
    let (_iface, status) = spawn_plain_client(&transport, endpoint, RECONNECT_WAIT).await;
    let stream = accept_within(&listener, "the client's connect").await;
    wait_until("the client to count its stream", || status.connected_streams() >= 1).await;
    (transport, identity, stream)
}

fn is_request_for(packet: &Packet, destination: AddressHash) -> bool {
    packet.header.packet_type == PacketType::Data
        && packet.data.as_slice().starts_with(destination.as_slice())
}

/// Whether each DATA packet on `stream` whose body starts with `destination` is HEADER_1
/// without a transport field, and its data, reading until `want` of them arrive.
async fn requests_for(
    stream: &mut TcpStream,
    destination: AddressHash,
    want: usize,
) -> Vec<(bool, Vec<u8>)> {
    let packets = read_until(stream, ANSWER_DEADLINE, |packets| {
        packets.iter().filter(|packet| is_request_for(packet, destination)).count() >= want
    })
    .await;
    packets
        .iter()
        .filter(|packet| is_request_for(packet, destination))
        .map(|packet| {
            let plain =
                packet.header.header_type == HeaderType::Type1 && packet.transport.is_none();
            (plain, packet.data.as_slice().to_vec())
        })
        .collect()
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn usage_probe_request_path_emits_the_python_1_6_2_stamped_layout() {
    let (transport, identity, mut stream) =
        requesting_transport("pr-probe-emit", probe_policy()).await;
    let destination = AddressHash::new_from_rand(OsRng);

    let trace = transport.request_path(&destination, None, None).await;
    assert_eq!(trace, QUEUED_ON_ONE_IFACE, "queued for the worker, nothing sent inline");
    let sent = requests_for(&mut stream, destination, 1).await;
    assert_eq!(sent.len(), 1, "exactly one request on the wire: {sent:?}");
    let (plain, data) = &sent[0];
    assert!(*plain, "HEADER_1, no transport field on a non-transport instance");
    assert_eq!(data.len(), PATH_REQUEST_STAMPED_LENGTH);
    assert_eq!(&data[16..32], identity.address_hash().as_slice(), "body carries own identity");
    assert_eq!(data[48..50], [PATH_REQUEST_EXT_MARKER, 0x00], "ext header");
    let (request, ext) = PathRequestStampExt::split_request(data).expect("64 bytes split");
    let ext = ext.expect("a 64-byte request has a block");
    assert!(ext.validate(&request[..16], &request[32..48], PROBE_COST), "stamp valid at pr_value");

    let _ = transport.request_path(&destination, None, None).await;
    let again = requests_for(&mut stream, destination, 1).await;
    assert_eq!(again.len(), 1);
    assert_ne!(again[0].1[32..48], data[32..48], "a fresh tag per request");

    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn usage_probe_request_path_without_emission_sends_48_bytes_with_identity() {
    let policy = StampPolicy::python_1_6_2().with_emit(false);
    let (transport, identity, mut stream) = requesting_transport("pr-probe-noemit", policy).await;
    let destination = AddressHash::new_from_rand(OsRng);

    let _ = transport.request_path(&destination, None, None).await;
    let sent = requests_for(&mut stream, destination, 1).await;
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].0, "HEADER_1, no transport field");
    assert_eq!(sent[0].1.len(), PATH_REQUEST_LENGTH);
    assert_eq!(&sent[0].1[16..32], identity.address_hash().as_slice());

    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn usage_probe_timed_out_grind_sends_nothing_and_max_timeout_still_sends() {
    let unreachable = StampPolicy::python_1_6_2()
        .with_pr_value(UNREACHABLE_COST)
        .expect("the unreachable cost is in range")
        .with_pr_stamp_timeout(Duration::from_millis(50));
    let (transport, _identity, mut stream) =
        requesting_transport("pr-probe-timeout", unreachable).await;
    let destination = AddressHash::new_from_rand(OsRng);
    let started = Instant::now();
    let trace = timeout(Duration::from_secs(10), transport.request_path(&destination, None, None))
        .await
        .expect("a queued request returns");
    assert!(started.elapsed() < Duration::from_secs(5), "returned without awaiting the grind");
    assert_eq!(trace, QUEUED_ON_ONE_IFACE, "matched the client, nothing sent inline");
    assert!(requests_for(&mut stream, destination, 0).await.is_empty(), "nothing sent");
    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");

    let unbounded = probe_policy().with_pr_stamp_timeout(Duration::MAX);
    let (transport, _identity, mut stream) =
        requesting_transport("pr-probe-maxtimeout", unbounded).await;
    let _ = transport.request_path(&destination, None, None).await;
    let sent = requests_for(&mut stream, destination, 1).await;
    assert_eq!(sent.len(), 1, "Duration::MAX timeout still sends");
    assert_eq!(sent[0].1.len(), PATH_REQUEST_STAMPED_LENGTH);
    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}

/// One line per case in `cases` whose request carrying its data drew a number of path
/// responses for `destination` other than its want. Cases that want none are sent as one
/// batch to a receiver on `policy`.
#[deny(clippy::await_holding_invalid_type)]
async fn wrong_answers(
    stream: &mut TcpStream,
    destination: AddressHash,
    policy: &StampPolicy,
    cases: &[(&str, Vec<u8>, usize)],
) -> Vec<String> {
    let dropped: Vec<(&str, Vec<u8>)> = cases
        .iter()
        .filter(|(_, _, want)| *want == 0)
        .map(|(name, data, _)| (*name, request_with_data(data)))
        .collect();
    let mut wrong = answered_of(stream, destination, policy, &dropped).await;
    for (name, data, want) in cases.iter().filter(|(_, _, want)| *want > 0) {
        let got =
            path_responses_to(stream, &request_with_data(data), destination, *want).await.len();
        if got != *want {
            wrong.push(format!("{name}: {got} answers, want {want}"));
        }
    }
    wrong
}

fn grind(destination: &[u8], tag: &[u8]) -> [u8; 14] {
    let options =
        GrindOptions::default().with_max_workers(2).with_deadline(Instant::now() + SAFETY_DEADLINE);
    let material = [destination, tag].concat();
    let (stamp, _) =
        found(generate_stamp(&material, PROBE_COST, 0, StampLength::Network, &options));
    stamp.as_slice().try_into().expect("a 14-byte stamp")
}

fn body(destination: AddressHash, tag: u8) -> Vec<u8> {
    let requester = AddressHash::new_from_rand(OsRng);
    [destination.as_slice(), requester.as_slice(), &[tag; 16]].concat()
}

fn stamped(destination: AddressHash, tag: u8, marker: u8, flags: u8, corrupt: bool) -> Vec<u8> {
    let body = body(destination, tag);
    let mut stamp = grind(destination.as_slice(), &[tag; 16]);
    if corrupt {
        stamp = (0..14)
            .map(|byte| {
                let mut bad = stamp;
                bad[byte] ^= 0xFF;
                bad
            })
            .find(|bad| {
                !PathRequestStampExt::new(*bad).validate(
                    destination.as_slice(),
                    &[tag; 16],
                    PROBE_COST,
                )
            })
            .expect("some single-byte corruption invalidates the stamp");
    }
    [&body[..], &[marker, flags], &stamp[..]].concat()
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn usage_probe_enforcing_ingress_edges() {
    let policy = probe_policy().with_emit(false);
    let (transport, handle, mut stream) =
        answering_transport("pr-probe-enforce", policy.clone()).await;
    let dst = handle.lock().await.desc.address_hash;

    let cases: Vec<(&str, Vec<u8>, usize)> = vec![
        ("empty", vec![], 0),
        ("16 bytes, tagless", dst.as_slice().to_vec(), 0),
        ("31 bytes", body(dst, 0x01)[..31].to_vec(), 0),
        ("32-byte legacy, unstamped", body(dst, 0x02)[..32].to_vec(), 0),
        ("48 bytes, unstamped", body(dst, 0x03), 0),
        ("63 bytes", stamped(dst, 0x04, 0xC1, 0x00, false)[..63].to_vec(), 0),
        ("65 bytes", [stamped(dst, 0x05, 0xC1, 0x00, false), vec![0]].concat(), 0),
        ("200 bytes", vec![0xAB; 200], 0),
        ("64, wrong marker", stamped(dst, 0x06, 0xC2, 0x00, false), 0),
        ("64, corrupt stamp", stamped(dst, 0x07, 0xC1, 0x00, true), 0),
        (
            "64, stamp for another tag",
            {
                let mut data = stamped(dst, 0x08, 0xC1, 0x00, false);
                data[32..48].copy_from_slice(&[0x09; 16]);
                data
            },
            0,
        ),
        ("64, valid, relayed flags 0xFF", stamped(dst, 0x0A, 0xC1, 0xFF, false), 1),
        ("64, valid stamp", stamped(dst, 0x0B, 0xC1, 0x00, false), 1),
    ];
    let wrong = wrong_answers(&mut stream, dst, &policy, &cases).await;
    assert!(wrong.is_empty(), "enforcing receiver: {wrong:#?}");
    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn usage_probe_lenient_ingress_edges() {
    let policy = probe_policy().with_emit(false).enforce(false);
    let (transport, handle, mut stream) =
        answering_transport("pr-probe-lenient", policy.clone()).await;
    let dst = handle.lock().await.desc.address_hash;

    let cases: Vec<(&str, Vec<u8>, usize)> = vec![
        ("49 bytes", [body(dst, 0x11), vec![0]].concat(), 0),
        ("65 bytes", [stamped(dst, 0x12, 0xC1, 0x00, false), vec![0]].concat(), 0),
        ("32-byte legacy", body(dst, 0x13)[..32].to_vec(), 1),
        ("48 bytes, unstamped", body(dst, 0x14), 1),
        ("64, corrupt stamp", stamped(dst, 0x15, 0xC1, 0x00, true), 1),
        ("64, valid stamp", stamped(dst, 0x16, 0xC1, 0x00, false), 1),
    ];
    let wrong = wrong_answers(&mut stream, dst, &policy, &cases).await;
    assert!(wrong.is_empty(), "lenient receiver: {wrong:#?}");
    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}
