//! Path requests from a raw TCP peer to a transport on the Python 1.6.2 policy, which
//! holds the destination a pinned Python 1.6.2 `Transport.request_path` asked for. An
//! enforcing transport answers the 64-byte stamped request for its tag and drops
//! requests of an invalid size or without a stamp (`RNS/Transport.py:2172-2232` @1.6.2);
//! without enforcement the unstamped request is answered too. The stamp is Python's, so
//! no test here grinds.

use std::sync::Arc;
use std::time::Duration;

use rns_transport::destination::{DestinationName, SingleInputDestination};
use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::{hdlc::Hdlc, TxDispatchTrace};
use rns_transport::packet::{Packet, PacketContext, PacketType};
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{StampPolicy, PATH_REQUEST_LENGTH};
use rns_transport::transport::{Transport, TransportConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;
use tokio::time::{timeout, Instant};

use super::accept_within::accept_within;
use super::packets_in::packets_in;
use super::read_for::read_for;
use super::spawn_plain_client::spawn_plain_client;
use super::wait_until::wait_until;
use super::{bytes, fixture};

const RECONNECT_WAIT: Duration = Duration::from_secs(60);
/// Long enough for a request to be answered, or sent, on a loaded host.
pub(super) const ANSWER_DEADLINE: Duration = Duration::from_secs(20);
/// How long the stream must stay silent after the expected packets, so an extra one is
/// seen too.
const QUIET_WINDOW: Duration = Duration::from_millis(500);
const STOP_WAIT: Duration = Duration::from_secs(10);
/// The trace `Transport::request_path` returns when an emitting policy queues the request
/// for its stamped path request worker on a transport with one outgoing interface.
pub(super) const QUEUED_ON_ONE_IFACE: TxDispatchTrace =
    TxDispatchTrace { matched_ifaces: 1, sent_ifaces: 0, queued_ifaces: 0, failed_ifaces: 0 };

/// A transport on `policy` holding the announce fixture's destination, its plain client
/// connected to a raw loopback listener; returns the destination and the stream.
#[deny(clippy::await_holding_invalid_type)]
pub(super) async fn answering_transport(
    name: &str,
    policy: StampPolicy,
) -> (Transport, Arc<Mutex<SingleInputDestination>>, TcpStream) {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let identity = PrivateIdentity::from_private_key_bytes(&bytes(
        &fixture()["announce"],
        "identity_private_key",
    ))
    .expect("fixture identity");
    let destination =
        transport.add_destination(identity, DestinationName::new("rns16vectors", "announce")).await;

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a loopback listener binds");
    let endpoint = listener.local_addr().expect("the listener has an address");
    let (_iface, status) = spawn_plain_client(&transport, endpoint, RECONNECT_WAIT).await;
    let stream = accept_within(&listener, "the client's connect").await;
    wait_until("the client to count its stream", || status.connected_streams() >= 1).await;
    (transport, destination, stream)
}

/// The path request packet Python wrote, with its data replaced by `data`.
pub(super) fn request_with_data(data: &[u8]) -> Vec<u8> {
    let raw = bytes(&fixture()["path_request"]["answerable"], "raw");
    let header = raw.len() - bytes(&fixture()["path_request"]["answerable"], "data").len();
    [&raw[..header], data].concat()
}

/// Reads `stream` until the packets on it satisfy `done` or `deadline` passes, then for
/// [`QUIET_WINDOW`] more, and returns every packet read. Reading on through the quiet
/// window keeps a frame split across reads whole.
#[deny(clippy::await_holding_invalid_type)]
pub(super) async fn read_until(
    stream: &mut TcpStream,
    deadline: Duration,
    done: impl Fn(&[Packet]) -> bool,
) -> Vec<Packet> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 1024];
    let give_up = Instant::now() + deadline;
    while !done(&packets_in(&raw)) {
        let left = give_up.saturating_duration_since(Instant::now());
        match timeout(left, stream.read(&mut buf)).await {
            Err(_) => break,
            Ok(Ok(0)) => panic!("the client closed the stream"),
            Ok(Ok(read)) => raw.extend_from_slice(&buf[..read]),
            Ok(Err(err)) => panic!("the read failed: {err}"),
        }
    }
    raw.extend(read_for(stream, QUIET_WINDOW).await);
    packets_in(&raw)
}

fn is_path_response_to(packet: &Packet, destination: AddressHash) -> bool {
    packet.header.packet_type == PacketType::Announce
        && packet.context == PacketContext::PathResponse
        && packet.destination == destination
}

/// Sends `raw` on `stream` and returns the path responses for `destination` that come
/// back, reading until `want` of them arrive.
#[deny(clippy::await_holding_invalid_type)]
pub(super) async fn path_responses_to(
    stream: &mut TcpStream,
    raw: &[u8],
    destination: AddressHash,
    want: usize,
) -> Vec<Packet> {
    let frame = Hdlc::frame(raw).expect("a path request frame");
    stream.write_all(&frame).await.expect("write the path request");
    let packets = read_until(stream, ANSWER_DEADLINE, |packets| {
        packets.iter().filter(|packet| is_path_response_to(packet, destination)).count() >= want
    })
    .await;
    packets.into_iter().filter(|packet| is_path_response_to(packet, destination)).collect()
}

/// Sends every named request in `requests` back to back and returns one line per request
/// that was answered, or nothing when the batch drew no path response for `destination`.
/// A replayed tag is a duplicate to the transport that saw it, so on an answer each
/// request is re-sent to its own fresh transport on `policy` to name the culprit.
#[deny(clippy::await_holding_invalid_type)]
pub(super) async fn answered_of(
    stream: &mut TcpStream,
    destination: AddressHash,
    policy: &StampPolicy,
    requests: &[(&str, Vec<u8>)],
) -> Vec<String> {
    for (_, raw) in requests {
        let frame = Hdlc::frame(raw).expect("a path request frame");
        stream.write_all(&frame).await.expect("write the path request");
    }
    let answered = packets_in(&read_for(stream, QUIET_WINDOW).await)
        .iter()
        .filter(|packet| is_path_response_to(packet, destination))
        .count();
    if answered == 0 {
        return Vec::new();
    }
    let mut culprits = Vec::new();
    for (name, raw) in requests {
        let (transport, _handle, mut alone) =
            answering_transport("pr-dropped-recheck", policy.clone()).await;
        let got = path_responses_to(&mut alone, raw, destination, 0).await.len();
        if got != 0 {
            culprits.push(format!("{name}: {got} answers, want 0"));
        }
        timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
    }
    if culprits.is_empty() {
        culprits.push(format!("the batch drew {answered} answers, no request alone does"));
    }
    culprits
}

/// An unstamped 48-byte request for `destination` with a tag no other request uses.
fn unstamped_request(destination: AddressHash, tag_byte: u8) -> Vec<u8> {
    let requester = AddressHash::new_from_rand(OsRng);
    let data = [destination.as_slice(), requester.as_slice(), &[tag_byte; 16]].concat();
    assert_eq!(data.len(), PATH_REQUEST_LENGTH);
    request_with_data(&data)
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn an_enforcing_transport_answers_only_the_stamped_request() {
    let answerable = fixture()["path_request"]["answerable"].clone();
    let policy = StampPolicy::python_1_6_2().with_emit(false);
    let (transport, handle, mut stream) = answering_transport("pr-enforcing", policy.clone()).await;
    let destination = handle.lock().await.desc.address_hash;
    assert_eq!(
        destination.as_slice(),
        bytes(&answerable, "destination_hash"),
        "the answerable request names the fixture destination"
    );

    let stamped = bytes(&answerable, "data");
    let oversized = request_with_data(&[&stamped[..PATH_REQUEST_LENGTH], &[0x00]].concat());
    let dropped = [
        ("a 49-byte request", oversized),
        ("an unstamped request", unstamped_request(destination, 0x48)),
    ];
    let answered = answered_of(&mut stream, destination, &policy, &dropped).await;
    assert!(answered.is_empty(), "dropped requests were answered: {answered:#?}");
    let answers = path_responses_to(&mut stream, &bytes(&answerable, "raw"), destination, 1).await;
    assert_eq!(answers.len(), 1, "the stamped request is answered");

    // The destination caches each path response under its request tag, so asking it for
    // the fixture tag again returns the very announce that answered the request.
    let tag = bytes(&answerable, "tag");
    let other_tag = [0x5A; 16];
    let (for_tag, for_other_tag) = {
        let mut handle = handle.lock().await;
        let for_tag = handle.path_response_with_tag(OsRng, None, Some(&tag)).expect("cached");
        let for_other_tag =
            handle.path_response_with_tag(OsRng, None, Some(&other_tag)).expect("fresh");
        (for_tag, for_other_tag)
    };
    assert_eq!(answers[0].data, for_tag.data, "the answer was built for the request tag");
    assert_ne!(answers[0].data, for_other_tag.data, "another tag gets another announce");

    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_transport_that_does_not_enforce_answers_an_unstamped_request() {
    let policy = StampPolicy::python_1_6_2().with_emit(false).enforce(false);
    let (transport, handle, mut stream) = answering_transport("pr-lenient", policy).await;
    let destination = handle.lock().await.desc.address_hash;

    assert_eq!(
        path_responses_to(&mut stream, &unstamped_request(destination, 0x49), destination, 1)
            .await
            .len(),
        1,
        "an unstamped request is answered"
    );

    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}
