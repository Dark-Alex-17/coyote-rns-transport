//! Received RNS 1.6.2 announce stamps, black-box over TCP, for the usage patterns the
//! receive probe does not walk:
//!
//! - a valid stamp is stripped in every policy mode, not only under enforcement
//!   (`RNS/Identity.py:875-877` @1.6.2 strips before the enforcement check);
//! - hostile frames on one stream (truncated, ext byte flipped, unstamped, garbage) are
//!   dropped without taking the interface down, and the next valid stamped announce on
//!   the same stream is still learned, stripped, with its link cost.

use std::time::Duration;

use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::hdlc::Hdlc;
use rns_transport::iface::tcp_server::TcpServer;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::{AnnounceEvent, Transport, TransportConfig};
use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::time::timeout;

#[path = "support/free_loopback_port.rs"]
mod free_loopback_port;
use free_loopback_port::free_loopback_port;

const LEARN: Duration = Duration::from_secs(10);

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json"))
        .expect("reference fixture")
}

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

fn destination_hash(fixture: &Value) -> AddressHash {
    AddressHash::new_from_hex_string(
        fixture["announce"]["destination_hash"].as_str().expect("destination_hash"),
    )
    .expect("destination hash hex")
}

async fn listener(policy: StampPolicy) -> (Transport, u16) {
    let port = free_loopback_port().await;
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new("stamp-robustness-probe", &identity, false);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let server = TcpServer::new(format!("127.0.0.1:{port}"), transport.iface_manager());
    transport.iface_manager().lock().await.spawn(server, TcpServer::spawn);
    (transport, port)
}

async fn connect(port: u16) -> TcpStream {
    for _ in 0..50 {
        if let Ok(stream) = TcpStream::connect(("127.0.0.1", port)).await {
            // Let the listener register the accepted child before frames arrive.
            tokio::time::sleep(Duration::from_millis(300)).await;
            return stream;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("connect to the listener");
}

async fn send(stream: &mut TcpStream, raw: &[u8]) {
    stream.write_all(&Hdlc::frame(raw).expect("frame")).await.expect("write frame");
    stream.flush().await.expect("flush");
}

async fn first_announce_for(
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

#[tokio::test]
async fn a_valid_stamp_is_stripped_in_every_policy_mode_over_tcp() {
    let fixture = fixture();
    let hash = destination_hash(&fixture);
    let lr_cost = fixture["announce"]["lr_cost"].as_f64().expect("lr_cost");
    let modes = [
        ("enforcing", StampPolicy::python_1_6_2()),
        ("not enforcing", StampPolicy::python_1_6_2().enforce(false)),
        ("disabled", StampPolicy::disabled()),
    ];
    for (mode, policy) in modes {
        for name in ["stamped", "stamped-no-app-data", "lxmf-msgpack"] {
            let (transport, port) = listener(policy.clone()).await;
            let mut announces = transport.recv_announces().await;
            let mut stream = connect(port).await;
            send(&mut stream, &hex_field(&case(&fixture, name)["raw"])).await;
            let event = first_announce_for(&mut announces, &hash, LEARN)
                .await
                .unwrap_or_else(|| panic!("{mode}/{name}: stamped announce not learned"));
            assert_eq!(
                event.app_data.as_slice(),
                hex_field(&case(&fixture, name)["app_data"]).as_slice(),
                "{mode}/{name}: app data is the original, stamp block stripped"
            );
            assert_eq!(
                transport.remote_link_cost(&hash).await,
                Some(lr_cost),
                "{mode}/{name}: link cost recorded"
            );
        }
    }
}

#[tokio::test]
async fn hostile_frames_do_not_stop_the_next_valid_stamped_announce() {
    let fixture = fixture();
    let hash = destination_hash(&fixture);
    let lr_cost = fixture["announce"]["lr_cost"].as_f64().expect("lr_cost");
    let stamped = hex_field(&case(&fixture, "stamped")["raw"]);
    let mut flipped = stamped.clone();
    let stamp_byte = flipped.len() - 10;
    flipped[stamp_byte] ^= 0x40;
    let hostile: Vec<Vec<u8>> = vec![
        stamped[..stamped.len() - 1].to_vec(),
        stamped[..stamped.len() - 18].to_vec(),
        flipped,
        hex_field(&case(&fixture, "unstamped")["raw"]),
        hex_field(&case(&fixture, "understamped")["raw"]),
        vec![0xC1; 3],
        Vec::from(&stamped[..20]),
    ];

    let (transport, port) = listener(StampPolicy::python_1_6_2()).await;
    let mut announces = transport.recv_announces().await;
    let mut stream = connect(port).await;
    for frame in &hostile {
        send(&mut stream, frame).await;
    }
    assert!(
        first_announce_for(&mut announces, &hash, Duration::from_secs(2)).await.is_none(),
        "every hostile frame is dropped under enforcement"
    );
    assert_eq!(transport.remote_link_cost(&hash).await, None, "no cost from a dropped frame");

    send(&mut stream, &stamped).await;
    let event = first_announce_for(&mut announces, &hash, LEARN)
        .await
        .expect("the stream still delivers the valid stamped announce");
    assert_eq!(
        event.app_data.as_slice(),
        hex_field(&case(&fixture, "stamped")["app_data"]).as_slice(),
        "stripped back to the original"
    );
    assert_eq!(transport.remote_link_cost(&hash).await, Some(lr_cost));
}
