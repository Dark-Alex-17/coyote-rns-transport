//! The per-resource hashmap stride rule between two Rust peers over loopback TCP, through
//! the public API only. A sender keeps Python's fixed 74-hash stride whenever every
//! stride-74 hashmap update the resource needs fits the link MTU, falls back to the
//! MTU-derived stride otherwise, advertises an empty hashmap when a full first segment
//! does not fit the link MDU, and the receiver accepts either stride.
//!
//! The cases sit beside `resource_hashmap_stride_rust_probe.rs`: Rust peers either side of
//! the 403-byte link a full stride-74 update needs (420, 403 and 402 bytes), a
//! four-segment resource at 420, and the stride chosen afresh per resource on one link.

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
const TRANSFER: Duration = Duration::from_secs(120);
const STOP_WAIT: Duration = Duration::from_secs(10);

/// The completed data and the part count the receiver's progress reported.
#[deny(clippy::await_holding_invalid_type)]
async fn first_complete(
    events: &mut broadcast::Receiver<ResourceEvent>,
    within: Duration,
) -> Result<(Vec<u8>, Option<usize>), String> {
    let wait = async {
        let mut parts = None;
        loop {
            match events.recv().await {
                Ok(event) => match event.kind {
                    ResourceEventKind::Progress(progress) => parts = Some(progress.total_parts),
                    ResourceEventKind::Complete(complete) => return Ok((complete.data, parts)),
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

/// Opens one link at `link_mtu` and sends each `(size, min_parts)` in turn over it,
/// asserting every resource arrives intact in more than `min_parts` parts.
#[deny(clippy::await_holding_invalid_type)]
async fn rust_to_rust_on_one_link(link_mtu: usize, sends: &[(usize, usize)]) {
    let port = free_loopback_port().await;
    let (server, _listener) = tcp_server_on("stride-usage-server", port, false).await;
    let mut inbound = server.resource_events();
    let destination = server
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("coyote", "strideusage"),
        )
        .await;
    let destination_hash: AddressHash = destination.lock().await.desc.address_hash;

    let mut config =
        TransportConfig::new("stride-usage-client", &PrivateIdentity::new_from_rand(OsRng), false);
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

    let mut outcomes = Vec::new();
    for &(size, min_parts) in sends {
        let mut payload = vec![0u8; size];
        OsRng.fill_bytes(&mut payload);
        client.send_resource(&link_id, payload.clone(), None).await.expect("advertised");
        let received = first_complete(&mut inbound, TRANSFER).await;
        let ok = received.is_ok();
        outcomes.push((size, min_parts, payload, received));
        if !ok {
            break;
        }
    }

    timeout(STOP_WAIT, client.stop()).await.expect("client stop completes");
    timeout(STOP_WAIT, server.stop()).await.expect("server stop completes");
    assert_eq!(outcomes.len(), sends.len(), "mtu {link_mtu}: a resource did not complete");
    for (size, min_parts, payload, received) in outcomes {
        let (data, parts) =
            received.unwrap_or_else(|error| panic!("mtu {link_mtu}, {size} bytes: {error}"));
        assert!(data == payload, "mtu {link_mtu}, {size} bytes: {} bytes that differ", data.len());
        let parts = parts.expect("the receiver reported progress");
        assert!(
            parts > min_parts,
            "mtu {link_mtu}, {size} bytes: {parts} parts, want > {min_parts}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_a_multi_segment_resource_over_a_420_byte_link() {
    // Past one stride-74 segment; the full first segment does not fit the advertisement.
    rust_to_rust_on_one_link(420, &[(30_000, 74)]).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_a_four_segment_resource_over_a_420_byte_link() {
    rust_to_rust_on_one_link(420, &[(100_000, 3 * 74)]).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn rust_peers_move_multi_segment_resources_either_side_of_the_403_byte_link() {
    // 403: a full stride-74 update just fits; 402: it does not, the fallback stride holds.
    rust_to_rust_on_one_link(403, &[(30_000, 74)]).await;
    rust_to_rust_on_one_link(402, &[(30_000, 74)]).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn one_link_picks_the_stride_per_resource() {
    // At 300: 46 parts keep the fixed stride, 94 parts fall back, then 46 parts again.
    rust_to_rust_on_one_link(300, &[(12_000, 45), (24 * 1024, 74), (12_000, 45)]).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn one_420_byte_link_carries_single_and_multi_segment_resources_in_turn() {
    rust_to_rust_on_one_link(420, &[(10_000, 20), (60_000, 148), (500, 0)]).await;
}
