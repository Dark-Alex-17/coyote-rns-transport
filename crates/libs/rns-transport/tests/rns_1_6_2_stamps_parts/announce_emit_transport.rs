//! Two transports on the Python 1.6.2 policy, linked over TCP loopback, hear each other:
//! registering a destination grinds its announce stamp for real in the background,
//! `try_send_announce` waits for it, and the enforcing peer accepts the stamped announce
//! with the stamp block stripped from its app data. The only test that runs a real
//! 25-bit announce grind, so it is ignored by default and runs only when asked for with
//! `--ignored`; the crate's unit tests inject the grind and stay the default coverage. It
//! holds the [`timing`] lock, so its grind does not slow the grinder's timed stop tests.

use std::time::{Duration, Instant};

use rns_transport::destination::DestinationName;
use rns_transport::identity::PrivateIdentity;
use rns_transport::iface::tcp_client::TcpClient;
use rns_transport::iface::tcp_server::TcpServer;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{self, StampPolicy};
use rns_transport::transport::{Transport, TransportConfig};
use tokio::time::timeout;

use super::free_loopback_port::free_loopback_port;
use super::learn_announce::learn_announce;
use super::{timing, FIND_WORKERS};

const CONNECT_WAIT: Duration = Duration::from_secs(15);
/// Generous: the grind's run time is random, on a few workers it can take minutes, and the
/// host may be loaded.
const GRIND_WAIT: Duration = Duration::from_secs(600);
const STOP_WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(20);

fn python_policy_transport(name: &str) -> Transport {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::python_1_6_2().with_max_workers(FIND_WORKERS));
    Transport::new(config)
}

#[deny(clippy::await_holding_invalid_type)]
async fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + CONNECT_WAIT;
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(POLL).await;
    }
}

#[test]
#[ignore = "runs a real 25-bit announce stamp grind of random duration, up to minutes; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn python_1_6_2_transports_hear_each_other_after_a_real_grind() {
    let _timing = timing();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("current_thread runtime");
    runtime.block_on(hear_each_other_after_a_real_grind());
}

#[deny(clippy::await_holding_invalid_type)]
async fn hear_each_other_after_a_real_grind() {
    assert!(StampPolicy::python_1_6_2().enforces(), "the receiving peer validates announce stamps");
    let listener = python_policy_transport("real-grind-listener");
    let port = free_loopback_port().await;
    let server = TcpServer::new(format!("127.0.0.1:{port}"), listener.iface_manager());
    let server_status = server.runtime_status_handle();
    listener.iface_manager().lock().await.spawn(server, TcpServer::spawn);
    wait_until("the listener to listen", || {
        server_status.to_json()["listener_state"].as_str() == Some("listening")
    })
    .await;

    let connector = python_policy_transport("real-grind-connector");
    let mut announces = connector.recv_announces().await;
    let client = TcpClient::new(format!("127.0.0.1:{port}"));
    let client_status = client.runtime_status_handle();
    let context = connector.iface_manager().lock().await.new_context(client);
    tokio::spawn(TcpClient::spawn(context));
    wait_until("the connector to connect", || {
        client_status.to_json()["stream_state"].as_str() == Some("connected")
    })
    .await;
    wait_until("the listener to accept", || {
        server_status.to_json()["accepted_connections"].as_u64() == Some(1)
    })
    .await;

    let destination = listener
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("rns16grind", "announce"),
        )
        .await;
    let address = destination.lock().await.desc.address_hash;
    assert!(destination.lock().await.emit_stamp(), "registration turns stamping on");

    timeout(GRIND_WAIT, listener.try_send_announce(&destination, Some(b"real grind")))
        .await
        .expect("the grind finishes")
        .expect("the stamped announce is sent");
    let (stamp, material, value) = {
        let destination = destination.lock().await;
        let stamp = *destination.stamp().expect("the ground stamp is kept");
        (stamp, destination.stamp_material(), destination.target_value())
    };
    assert!(stamp::stamp_valid(&stamp, value, &material), "the ground stamp reaches its value");

    let event = learn_announce("stamped announce", &mut announces, &address, GRIND_WAIT).await;
    assert_eq!(
        event.app_data.as_slice(),
        b"real grind",
        "the enforcing peer accepted the stamp and stripped the stamp block"
    );

    timeout(STOP_WAIT, connector.stop()).await.expect("connector stop");
    timeout(STOP_WAIT, listener.stop()).await.expect("listener stop");
}
