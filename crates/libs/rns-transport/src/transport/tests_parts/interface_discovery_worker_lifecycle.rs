// A discovery worker that ends on its own, by a panic or a closed announce stream, leaves
// the transport running and is reaped by the next start or stop.

use crate::discovery::worker::DiscoveryWorker;

const WORKER_PANIC: &str = "discovery worker test panic";

impl DiscoveryHarness {
    fn install_worker(&self, worker: DiscoveryWorker) {
        let mut slot = self.transport.discovery_worker.lock().expect("discovery worker slot");
        assert!(slot.replace(worker).is_none(), "no worker was running");
    }

    async fn installed_worker_finished(&self) {
        wait_for("the installed worker to end", || {
            let slot = self.transport.discovery_worker.lock().expect("discovery worker slot");
            slot.as_ref().is_some_and(DiscoveryWorker::is_finished).then_some(())
        })
        .await;
    }

    fn panicking_worker(&self) -> DiscoveryWorker {
        let task = tokio::spawn(async { panic!("{WORKER_PANIC}") });
        DiscoveryWorker::from_task(self.transport.cancel.child_token(), task)
    }

    /// Injects the plain Python announce and checks that `recv_announces` delivers it and
    /// the running worker stores it.
    async fn delivers_and_stores(&self) {
        let mut announces = self.transport.recv_announces().await;
        let (packet, expected) = discovery_case("plain");
        let destination = packet.destination;
        self.inject(packet).await;
        let event = timeout(DISCOVERY_WAIT, announces.recv()).await.expect("event").expect("open");
        assert_eq!(event.destination.lock().await.desc.address_hash, destination);
        assert_matches_python(&self.stored().await, &expected);
    }

    async fn panic_warning(&self) {
        let (level, _) = self.log_line(&["did not finish cleanly", "panicked"]).await;
        assert_eq!(level, log::Level::Warn);
    }
}

#[tokio::test]
async fn a_worker_whose_announce_stream_closed_leaves_the_transport_running() {
    use crate::discovery::worker::{spawn, WorkerSettings};

    let harness = DiscoveryHarness::new("discovery-stream-closed", StampPolicy::python_1_6_2()).await;
    let (announce_tx, announces) = broadcast::channel(1);
    let settings = WorkerSettings::new(
        &DiscoveryClientOptions::default(),
        InterfaceDiscoveryStore::new(harness.root.path()),
    );
    harness.install_worker(spawn(
        harness.name.clone(),
        announces,
        harness.transport.get_handler(),
        harness.transport.iface_manager(),
        settings,
        harness.transport.cancel.child_token(),
    ));
    drop(announce_tx);
    harness.installed_worker_finished().await;
    harness.log_line(&["announce stream closed"]).await;
    assert!(!harness.transport.cancel.is_cancelled());

    harness.transport.start_interface_discovery(Default::default()).await.expect("restart");
    harness.delivers_and_stores().await;
    assert!(harness.transport.stop_interface_discovery().await);
    assert!(discovery_worker_records_for(&harness.name)
        .iter()
        .all(|(_, line)| !line.contains("did not finish cleanly")));
}

#[tokio::test]
async fn a_panicked_worker_is_warned_and_replaced_by_the_next_start() {
    let harness = DiscoveryHarness::new("discovery-panic-start", StampPolicy::python_1_6_2()).await;
    harness.install_worker(harness.panicking_worker());
    harness.installed_worker_finished().await;
    assert!(!harness.transport.cancel.is_cancelled());

    harness.transport.start_interface_discovery(Default::default()).await.expect("restart");
    harness.panic_warning().await;
    assert!(!harness.transport.cancel.is_cancelled());
    harness.delivers_and_stores().await;
    assert!(harness.transport.stop_interface_discovery().await);
}

#[tokio::test]
async fn a_panicked_worker_is_warned_by_stop_and_a_later_start_succeeds() {
    let harness = DiscoveryHarness::new("discovery-panic-stop", StampPolicy::python_1_6_2()).await;
    harness.install_worker(harness.panicking_worker());
    harness.installed_worker_finished().await;

    assert!(harness.transport.stop_interface_discovery().await);
    harness.panic_warning().await;
    assert!(!harness.transport.cancel.is_cancelled());
    harness.transport.start_interface_discovery(Default::default()).await.expect("restart");
    harness.delivers_and_stores().await;
    assert!(harness.transport.stop_interface_discovery().await);
}
