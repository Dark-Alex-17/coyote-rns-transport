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
use rns_transport::iface::hdlc::Hdlc;
use rns_transport::packet::{Packet, PacketContext, PacketType};
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{StampPolicy, PATH_REQUEST_LENGTH};
use rns_transport::transport::{Transport, TransportConfig};
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;
use tokio::time::timeout;

use super::accept_within::accept_within;
use super::packets_in::packets_in;
use super::read_for::read_for;
use super::spawn_plain_client::spawn_plain_client;
use super::wait_until::wait_until;
use super::{bytes, fixture};

const RECONNECT_WAIT: Duration = Duration::from_secs(60);
/// Long enough for a request on the stream to be answered on a loaded host.
const ANSWER_WINDOW: Duration = Duration::from_secs(2);
const STOP_WAIT: Duration = Duration::from_secs(10);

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

/// Sends `raw` on `stream` and returns the path responses for `destination` that come
/// back.
#[deny(clippy::await_holding_invalid_type)]
pub(super) async fn path_responses_to(
    stream: &mut TcpStream,
    raw: &[u8],
    destination: AddressHash,
) -> Vec<Packet> {
    let frame = Hdlc::frame(raw).expect("a path request frame");
    stream.write_all(&frame).await.expect("write the path request");
    packets_in(&read_for(stream, ANSWER_WINDOW).await)
        .into_iter()
        .filter(|packet| {
            packet.header.packet_type == PacketType::Announce
                && packet.context == PacketContext::PathResponse
                && packet.destination == destination
        })
        .collect()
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
    let (transport, handle, mut stream) =
        answering_transport("pr-enforcing", StampPolicy::python_1_6_2().with_emit(false)).await;
    let destination = handle.lock().await.desc.address_hash;
    assert_eq!(
        destination.as_slice(),
        bytes(&answerable, "destination_hash"),
        "the answerable request names the fixture destination"
    );

    let stamped = bytes(&answerable, "data");
    let oversized = request_with_data(&[&stamped[..PATH_REQUEST_LENGTH], &[0x00]].concat());
    assert!(
        path_responses_to(&mut stream, &oversized, destination).await.is_empty(),
        "a 49-byte request is dropped"
    );
    assert!(
        path_responses_to(&mut stream, &unstamped_request(destination, 0x48), destination)
            .await
            .is_empty(),
        "an unstamped request is dropped"
    );
    let answers = path_responses_to(&mut stream, &bytes(&answerable, "raw"), destination).await;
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
        path_responses_to(&mut stream, &unstamped_request(destination, 0x49), destination)
            .await
            .len(),
        1,
        "an unstamped request is answered"
    );

    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
}
