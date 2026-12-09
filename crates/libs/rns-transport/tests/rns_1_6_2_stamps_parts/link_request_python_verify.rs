use std::time::Duration;

use rns_transport::destination::{DestinationName, SingleInputDestination};
use rns_transport::identity::PrivateIdentity;
use rns_transport::packet::{Header, Packet, PacketDataBuffer, PacketType};
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{self, StampPolicy};
use rns_transport::transport::{Transport, TransportConfig};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio::time::timeout;

use super::accept_within::accept_within;
use super::path_request_ingress::{read_until, ANSWER_DEADLINE};
use super::python_verify::{pinned_python_repo, run_python_verify};
use super::spawn_plain_client::spawn_plain_client;
use super::wait_until::wait_until;
use super::{bytes, fixture};

/// The names the generator gives the link request fixture's destination.
const APP_NAME: &str = "rns16vectors";
const ASPECT: &str = "link";
const RECONNECT_WAIT: Duration = Duration::from_secs(60);
const STOP_WAIT: Duration = Duration::from_secs(10);

fn fixture_destination() -> SingleInputDestination {
    let identity = PrivateIdentity::from_private_key_bytes(&bytes(
        &fixture()["link_request"],
        "identity_private_key",
    ))
    .expect("fixture identity");
    SingleInputDestination::new(identity, DestinationName::new(APP_NAME, ASPECT))
}

fn link_request_record(raw: &[u8]) -> Value {
    let link_request = &fixture()["link_request"];
    json!({
        "kind": "link_request",
        "hex": hex::encode(raw),
        "params": {
            "identity_private_key": link_request["identity_private_key"],
            "app_name": APP_NAME,
            "aspects": [ASPECT],
        },
    })
}

/// The link request a transport on the Python 1.6.2 policy puts on a raw loopback stream
/// when it opens a link to the fixture destination, which announced no cost, so its key
/// is ground at the default link cost.
#[deny(clippy::await_holding_invalid_type)]
async fn emitted_link_request(destination: &SingleInputDestination) -> Packet {
    let mut config =
        TransportConfig::new("lr-verify", &PrivateIdentity::new_from_rand(OsRng), true);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    let transport = Transport::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a loopback listener binds");
    let endpoint = listener.local_addr().expect("the listener has an address");
    let (_iface, status) = spawn_plain_client(&transport, endpoint, RECONNECT_WAIT).await;
    let mut stream = accept_within(&listener, "the client's connect").await;
    wait_until("the client to count its stream", || status.connected_streams() >= 1).await;

    let link = transport.link(destination.desc).await.expect("a stamped link request is sent");
    assert_eq!(
        link.lock().await.stamp_cost(),
        Some(StampPolicy::python_1_6_2().default_link_cost())
    );
    let is_request = |packet: &Packet| packet.header.packet_type == PacketType::LinkRequest;
    let requests: Vec<_> =
        read_until(&mut stream, ANSWER_DEADLINE, |packets| packets.iter().any(is_request))
            .await
            .into_iter()
            .filter(is_request)
            .collect();
    assert_eq!(requests.len(), 1, "one link request on the stream");
    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
    requests[0].clone()
}

#[tokio::test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; TASK-086 runs it in the hil-pr step"] // TASK-086
async fn rust_link_requests_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();
    let destination = fixture_destination();
    let address = destination.desc.address_hash;
    assert_eq!(hex::encode(address.as_slice()), fixture()["link_request"]["destination_hash"]);
    let request = emitted_link_request(&destination).await;
    assert_eq!(request.destination, address);
    let data = request.data.as_slice();
    let material = [address.as_slice(), &data[32..64]].concat();
    assert!(
        stamp::stamp_valid(&data[..32], destination.link_cost(), &material),
        "the emitted key is a stamp at the destination's link cost"
    );
    let raw = request.to_bytes().expect("the request serializes");
    let output = run_python_verify(
        &python_repo,
        &[link_request_record(&raw)],
        "rust_link_requests_validate_in_pinned_python",
    );
    assert!(
        output.status.success(),
        "pinned Python rejected a Rust link request: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout).trim());

    let understamped = fixture()["link_request"]["cases"]
        .as_array()
        .expect("link request cases")
        .iter()
        .find(|case| case["valid"] == false)
        .map(|case| bytes(case, "request_data_with_mtu"))
        .expect("an understamped link request case");
    assert!(!stamp::stamp_valid(
        &understamped[..32],
        destination.link_cost(),
        &[address.as_slice(), &understamped[32..64]].concat()
    ));
    let understamped = Packet {
        header: Header { packet_type: PacketType::LinkRequest, ..Default::default() },
        destination: address,
        data: PacketDataBuffer::new_from_slice(&understamped),
        ..Default::default()
    };
    let rejected = run_python_verify(
        &python_repo,
        &[link_request_record(&understamped.to_bytes().expect("the request serializes"))],
        "rust_link_requests_validate_in_pinned_python_rejects",
    );
    assert!(!rejected.status.success(), "pinned Python accepted an understamped link request");
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(stderr.contains("rejected"), "Python refused the record itself: {stderr}");
}
