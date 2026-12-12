// Interface discovery on a client of a Rust shared instance: the client registers the
// discovery destination type with the instance's RPC listener, and a pinned Python 1.6.2
// discovery announce heard by the instance is stored by the client.

use crate::transport::shared_instance_rpc::tests::AcceptingRpcListener;

#[tokio::test]
async fn interface_discovery_shared_instance_client_registers_and_stores_a_relayed_announce() {
    install_test_logger();
    let server = shared_instance_server().await;
    let (rx, _tx, ingress) = {
        let manager = server.transport.iface_manager();
        let mut manager = manager.lock().await;
        let channel = manager.new_channel(16);
        let config =
            crate::iface::InterfaceSharedConfig { ingress_control: Some(false), ..Default::default() };
        assert!(manager.set_shared_config(*channel.address(), config));
        let ingress = *channel.address();
        let (rx, tx) = channel.split();
        (rx, tx, ingress)
    };
    let client = shared_instance_client("discovery-shared-instance-client", &server).await;
    server.await_accepted_connections(1).await;

    let root = tempfile::tempdir().expect("tempdir");
    let rpc = AcceptingRpcListener::spawn().await;
    let options = DiscoveryClientOptions::default()
        .with_storage_path(root.path())
        .with_shared_instance_rpc(rpc.endpoint(), AcceptingRpcListener::key());
    client.transport.start_interface_discovery(options).await.expect("start");

    let request = timeout(DISCOVERY_WAIT, rpc.request()).await.expect("registration sent");
    let sent = rmpv::decode::read_value(&mut request.as_slice()).expect("msgpack request");
    let registered = sent.as_map().and_then(|map| {
        map.iter().find(|(key, _)| key.as_str() == Some("wants_destination_type"))
    });
    assert_eq!(
        registered.and_then(|(_, value)| value.as_str()),
        Some("rnstransport.discovery.interface")
    );

    let (packet, expected) = discovery_case("plain");
    rx.send(RxMessage { address: ingress, packet, source: Default::default() })
        .await
        .expect("interface rx channel open");
    wait_until(
        "the client to store the relayed discovery announce",
        || !DiscoveryHarness::records_in(root.path()).is_empty(),
        || format!("{:?}", DiscoveryHarness::records_in(root.path())),
    )
    .await;
    let records = DiscoveryHarness::records_in(root.path());
    assert_eq!(records.len(), 1, "one discovered interface");
    assert_matches_python(&records[0], &expected);
    client.transport.stop_interface_discovery().await;
}
