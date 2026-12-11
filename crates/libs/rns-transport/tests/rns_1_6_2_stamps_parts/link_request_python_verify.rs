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

/// The fixture's link request `case` framed as a request packet to `destination`, its
/// data the case's key and Ed25519 key with MTU signalling.
fn fixture_case_request(destination: &SingleInputDestination, case: &str) -> (Packet, Vec<u8>) {
    let data = fixture()["link_request"]["cases"]
        .as_array()
        .expect("link request cases")
        .iter()
        .find(|candidate| candidate["name"] == case)
        .map(|candidate| bytes(candidate, "request_data_with_mtu"))
        .unwrap_or_else(|| panic!("a {case} link request case"));
    let packet = Packet {
        header: Header { packet_type: PacketType::LinkRequest, ..Default::default() },
        destination: destination.desc.address_hash,
        data: PacketDataBuffer::new_from_slice(&data),
        ..Default::default()
    };
    (packet, data)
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
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn rust_link_requests_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();
    let destination = fixture_destination();
    let address = destination.desc.address_hash;
    assert_eq!(hex::encode(address.as_slice()), fixture()["link_request"]["destination_hash"]);
    let link_cost = destination.link_cost();
    assert_eq!(link_cost, StampPolicy::python_1_6_2().default_link_cost());
    assert!(link_cost > 0.0, "the fixture destination's link requests are stamped");
    let request = emitted_link_request(&destination).await;
    assert_eq!(request.destination, address);
    let data = request.data.as_slice();
    let material = [address.as_slice(), &data[32..64]].concat();
    assert!(
        stamp::stamp_valid(&data[..32], link_cost, &material),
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

    for (case, valid) in [("valid", true), ("understamped", false)] {
        let (packet, data) = fixture_case_request(&destination, case);
        let material = [address.as_slice(), &data[32..64]].concat();
        assert_eq!(stamp::stamp_valid(&data[..32], link_cost, &material), valid, "{case} key");
        let output = run_python_verify(
            &python_repo,
            &[link_request_record(&packet.to_bytes().expect("the request serializes"))],
            &format!("rust_link_requests_validate_in_pinned_python_{case}"),
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.success(),
            valid,
            "pinned Python on the {case} case: {stdout}{stderr}"
        );
        if !valid {
            assert!(
                stderr.contains("insufficient link request stamp"),
                "Python refused the {case} case for its stamp: {stderr}"
            );
        }
    }
}
