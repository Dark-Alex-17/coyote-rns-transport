//! Two Rust transports over loopback TCP trade a multi-segment resource on links held to
//! 300 bytes, 256 bytes (the smallest MTU a `TcpClient` takes; a 220-byte LoRa link is
//! covered in-crate) and 500 bytes. On the two small links the largest
//! 74-hash hashmap update does not fit, so the sender falls back to the stride the link
//! MDU leaves room for, and Rust peers still complete (README "Known divergences").

use std::time::Duration;

use rns_transport::destination::DestinationName;
use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::tcp_client::TcpClient;
use rns_transport::rand_core::{OsRng, RngCore};
use rns_transport::resource::{ResourceEvent, ResourceEventKind};
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::{Transport, TransportConfig};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::time::timeout;

#[path = "support/await_activated.rs"]
mod await_activated;
use await_activated::await_activated;
#[path = "support/free_loopback_port.rs"]
mod free_loopback_port;
use free_loopback_port::free_loopback_port;
#[path = "support/tcp_server_on.rs"]
mod tcp_server_on;
#[path = "support/wait_until_within.rs"]
mod wait_until_within;
use tcp_server_on::tcp_server_on;

const STEP: Duration = Duration::from_secs(20);
const TRANSFER: Duration = Duration::from_secs(90);
const STOP_WAIT: Duration = Duration::from_secs(10);

#[deny(clippy::await_holding_invalid_type)]
async fn first_complete(
    events: &mut broadcast::Receiver<ResourceEvent>,
    within: Duration,
) -> Result<Vec<u8>, String> {
    let wait = async {
        loop {
            match events.recv().await {
                Ok(event) => match event.kind {
                    ResourceEventKind::Complete(complete) => return Ok(complete.data),
                    ResourceEventKind::InboundFailed(failure) => {
                        return Err(format!("inbound failed: {}", failure.reason))
                    }
                    _ => {}
                },
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return Err("resource event channel closed".to_string()),
            }
        }
    };
    timeout(within, wait).await.unwrap_or_else(|_| Err(format!("nothing completed in {within:?}")))
}

#[deny(clippy::await_holding_invalid_type)]
async fn rust_to_rust(link_mtu: usize, size: usize) {
    let port = free_loopback_port().await;
    let (server, _listener) = tcp_server_on("stride-server", port, false).await;
    let mut inbound = server.resource_events();
    let destination = server
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("coyote", "stride"),
        )
        .await;
    let destination_hash: AddressHash = destination.lock().await.desc.address_hash;

    let mut config =
        TransportConfig::new("stride-client", &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::disabled());
    let client = Transport::new(config);
    let mut announces = client.recv_announces().await;
    let mut link_events = client.out_link_events();
    let iface = TcpClient::new(format!("127.0.0.1:{port}")).with_mtu(link_mtu);
    client.iface_manager().lock().await.spawn(iface, TcpClient::spawn);

    let announce = timeout(STEP, async {
        loop {
            server.send_announce(&destination, None).await;
            if let Ok(Ok(event)) = timeout(Duration::from_millis(500), announces.recv()).await {
                if event.destination.lock().await.desc.address_hash == destination_hash {
                    return event;
                }
            }
        }
    })
    .await
    .expect("the client learns the server's announce");
    let desc = announce.destination.lock().await.desc;
    let link = client.link(desc).await.expect("a link request is sent");
    let link_id = *link.lock().await.id();
    await_activated(&mut link_events, link_id, "the link to the server", STEP).await;
    assert_eq!(link.lock().await.link_mtu(), link_mtu);

    let mut payload = vec![0u8; size];
    OsRng.fill_bytes(&mut payload);
    client.send_resource(&link_id, payload.clone(), None).await.expect("advertised");
    let received = first_complete(&mut inbound, TRANSFER).await;

    timeout(STOP_WAIT, client.stop()).await.expect("client stop completes");
    timeout(STOP_WAIT, server.stop()).await.expect("server stop completes");
    let data = received.unwrap_or_else(|error| panic!("mtu {link_mtu}: {error}"));
    assert!(data == payload, "mtu {link_mtu}: {} bytes that differ", data.len());
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_a_multi_segment_resource_over_a_300_byte_link() {
    // About 93 parts of 264 bytes: past the 46 a stride-74 update carries at 300.
    rust_to_rust(300, 24 * 1024).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_a_multi_segment_resource_over_the_smallest_tcp_link() {
    // About 55 parts of 220 bytes on a 256-byte link.
    rust_to_rust(256, 12_000).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_a_multi_segment_resource_over_a_default_link() {
    // About 89 parts of 464 bytes on a 500-byte link, two stride-74 segments.
    rust_to_rust(500, 40 * 1024).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_resources_either_side_of_the_300_byte_fixed_stride_boundary() {
    // 264-byte parts at 300: about 46 parts (the most whose single stride-74 update fits,
    // so the fixed stride holds) and about 47 parts (the MTU-derived stride takes over).
    rust_to_rust(300, 12_000).await;
    rust_to_rust(300, 12_300).await;
}
