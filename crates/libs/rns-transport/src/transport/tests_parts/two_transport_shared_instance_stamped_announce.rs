// A shared-instance client whose policy stamps announces: the registration announce and the
// reconnect re-announce both wait for the destination's grind, then reach a shared instance
// that enforces stamps. The grind is the injected fixture-stamp grind of
// `announce_emit_transport.rs`; the client and server shapes are those of
// `two_transport_shared_instance.rs` with the Python 1.6.2 policy set.

#[deny(clippy::await_holding_invalid_type)]
async fn stamping_shared_instance_server() -> SharedInstanceServer {
    let port = free_loopback_port().await;
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new("shared-instance-stamped", &identity, false);
    config.set_transport_enabled(true);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    let transport = Transport::new(config);
    let server = TcpServer::new(format!("127.0.0.1:{port}"), transport.iface_manager())
        .with_client_mtu(TcpClient::DEFAULT_MTU);
    let status = server.runtime_status_handle();
    transport.iface_manager().lock().await.spawn(server, TcpServer::spawn);
    wait_until(
        "shared instance to listen",
        || status.to_json()["listener_state"].as_str() == Some("listening"),
        || status.to_json().to_string(),
    )
    .await;
    SharedInstanceServer { transport, port, status }
}

#[deny(clippy::await_holding_invalid_type)]
async fn stamping_shared_instance_client(
    name: &str,
    server: &SharedInstanceServer,
    grind: AnnounceGrind,
) -> SharedInstanceClient {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new(name, &identity, false);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    let transport = Transport::with_announce_grind(config, grind);
    let announces = transport.recv_announces().await;
    let iface = transport
        .attach_shared_instance(server.endpoint(), SharedInstanceOptions::default())
        .await
        .expect("attach to the shared instance");
    server.await_accepted_connections(1).await;
    SharedInstanceClient { transport, announces, iface }
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn registration_announce_waits_for_the_stamp_then_reaches_the_shared_instance() {
    let server = stamping_shared_instance_server().await;
    let mut server_announces = server.transport.recv_announces().await;
    let gate = GatedGrind::default();
    let client =
        stamping_shared_instance_client("stamped-registration", &server, gate.grind()).await;

    let destination = client.transport.register_destination(emit_fixture_destination()).await;
    let address = destination.lock().await.desc.address_hash;
    let early = timeout(Duration::from_millis(500), server_announces.recv()).await;
    assert!(early.is_err(), "nothing is announced before the stamp is ready");

    gate.release();
    let (desc, _) = shared_instance_learn_announce(&mut server_announces, &address).await;
    assert_eq!(desc.address_hash, address, "the enforcing shared instance accepts the announce");
    assert_eq!(gate.calls(), 1);

    timeout(STOP_TIMEOUT, client.transport.stop()).await.expect("client stop completes");
    timeout(STOP_TIMEOUT, server.transport.stop()).await.expect("shared instance stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn registration_announce_skips_a_destination_deregistered_during_its_stamp_wait() {
    install_test_logger();
    let name = "stamped-deregistered";
    let server = stamping_shared_instance_server().await;
    let mut server_announces = server.transport.recv_announces().await;
    let gate = GatedGrind::default();
    let client = stamping_shared_instance_client(name, &server, gate.grind()).await;

    let destination = client.transport.register_destination(emit_fixture_destination()).await;
    let address = destination.lock().await.desc.address_hash;
    gate.wait_for_calls(1).await;
    let waiting = || {
        shared_instance_records_for(name)
            .iter()
            .any(|(_, record)| record.contains("waits for the stamp"))
    };
    timeout(EMIT_WAIT, async {
        while !waiting() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the registration announce waits for the stamp");
    assert!(client.transport.deregister_destination(&address).await);
    gate.release();

    let skipped = || {
        shared_instance_records_for(name)
            .into_iter()
            .filter(|(_, record)| record.contains("skipped, no longer registered"))
            .collect::<Vec<_>>()
    };
    timeout(EMIT_WAIT, async {
        while skipped().is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the registration announce logs the skip");
    let records = skipped();
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].0, log::Level::Debug, "{records:?}");
    assert!(
        timeout(Duration::from_millis(500), server_announces.recv()).await.is_err(),
        "the deregistered destination is not announced"
    );

    timeout(STOP_TIMEOUT, client.transport.stop()).await.expect("client stop completes");
    timeout(STOP_TIMEOUT, server.transport.stop()).await.expect("shared instance stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn reannounce_sends_stamped_destinations_before_waiting_on_a_grind() {
    const GATED_DESTINATIONS: usize = 8;
    let gate = GatedGrind::default();
    let transport =
        emitting_transport("stamped-reannounce-order", StampPolicy::python_1_6_2(), gate.grind());
    let mut channel = capture_iface(&transport).await;
    for _ in 0..GATED_DESTINATIONS {
        transport
            .add_destination(
                PrivateIdentity::new_from_rand(OsRng),
                DestinationName::new("emit", "gated"),
            )
            .await;
    }
    let mut stamped = emit_fixture_destination();
    stamped.set_stamp(emit_fixture_stamp()).expect("fixture stamp");
    let stamped = transport.register_destination(stamped).await;
    let stamped_address = stamped.lock().await.desc.address_hash;
    gate.wait_for_calls(1).await;

    let reannounce = transport.announce_destinations_to_shared_instance();
    tokio::pin!(reannounce);
    let early = tokio::select! {
        biased;
        packet = next_announce_of(&mut channel, stamped_address, EMIT_WAIT) => packet,
        announced = &mut reannounce => {
            panic!("the re-announce returned {announced} with the grind gated")
        }
    };
    let packet = early.expect("the stamped destination is announced while a grind is gated");
    assert_eq!(packet.context, PacketContext::PathResponse);
    assert_eq!(gate.calls(), 1, "the gated grind still holds the permit");

    gate.release();
    let announced = timeout(EMIT_WAIT, reannounce).await.expect("the re-announce returns");
    assert_eq!(announced, 1, "the gated destinations get no valid stamp from the fixture grind");
    timeout(STOP_TIMEOUT, transport.stop()).await.expect("transport stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn reconnect_reannounce_waits_for_the_stamp() {
    let server = stamping_shared_instance_server().await;
    let gate = GatedGrind::default();
    let client = stamping_shared_instance_client("stamped-reannounce", &server, gate.grind()).await;
    client.transport.register_destination(emit_fixture_destination()).await;

    let reannounce = client.transport.announce_destinations_to_shared_instance();
    tokio::pin!(reannounce);
    assert!(
        timeout(Duration::from_millis(300), &mut reannounce).await.is_err(),
        "the re-announce waits for the stamp"
    );
    gate.release();
    let announced = timeout(EMIT_WAIT, reannounce).await.expect("the re-announce returns");
    assert_eq!(announced, 1);

    timeout(STOP_TIMEOUT, client.transport.stop()).await.expect("client stop completes");
    timeout(STOP_TIMEOUT, server.transport.stop()).await.expect("shared instance stop completes");
}

/// The counterpart of `reconnect_reannounce_waits_for_the_stamp`, which announces the
/// same destination once its stamp is ready when it stays registered.
#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn reannounce_skips_a_destination_deregistered_during_its_stamp_wait() {
    let gate = GatedGrind::default();
    let transport = emitting_transport(
        "stamped-reannounce-deregistered",
        StampPolicy::python_1_6_2(),
        gate.grind(),
    );
    let mut channel = capture_iface(&transport).await;
    let destination = transport.register_destination(emit_fixture_destination()).await;
    let address = destination.lock().await.desc.address_hash;
    gate.wait_for_calls(1).await;

    let reannounce = transport.announce_destinations_to_shared_instance();
    tokio::pin!(reannounce);
    assert!(
        timeout(Duration::from_millis(300), &mut reannounce).await.is_err(),
        "the re-announce waits for the stamp"
    );
    assert!(transport.deregister_destination(&address).await);
    gate.release();

    let announced = timeout(EMIT_WAIT, reannounce).await.expect("the re-announce returns");
    assert_eq!(announced, 0, "the deregistered destination is skipped");
    assert!(
        next_announce_of(&mut channel, address, Duration::from_millis(500)).await.is_none(),
        "the deregistered destination is not announced"
    );
    timeout(STOP_TIMEOUT, transport.stop()).await.expect("transport stop completes");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn shared_instance_announce_logs_stamp_unavailable_at_debug() {
    install_test_logger();
    let name = "stamped-unavailable";
    let server = stamping_shared_instance_server().await;
    let failing: AnnounceGrind =
        Arc::new(|_material, _value, _options| Ok(GrindOutcome::Cancelled));
    let client = stamping_shared_instance_client(name, &server, failing).await;
    client.transport.register_destination(emit_fixture_destination()).await;

    assert_eq!(client.transport.announce_destinations_to_shared_instance().await, 0);
    let unavailable_count = || {
        shared_instance_records_for(name)
            .iter()
            .filter(|(_, record)| record.contains("StampUnavailable"))
            .count()
    };
    timeout(EMIT_WAIT, async {
        while unavailable_count() < 2 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("both emitters log the missing stamp");

    let records = shared_instance_records_for(name);
    assert!(
        records
            .iter()
            .any(|(level, record)| *level == log::Level::Debug
                && record.contains("waits for the stamp")),
        "{records:?}"
    );
    let unavailable = records
        .iter()
        .filter(|(_, record)| record.contains("StampUnavailable"))
        .collect::<Vec<_>>();
    assert!(unavailable.len() >= 2, "both emitters log the missing stamp: {records:?}");
    assert!(unavailable.iter().all(|(level, _)| *level == log::Level::Debug), "{records:?}");
    assert!(records.iter().all(|(level, _)| *level > log::Level::Warn), "{records:?}");

    timeout(STOP_TIMEOUT, client.transport.stop()).await.expect("client stop completes");
    timeout(STOP_TIMEOUT, server.transport.stop()).await.expect("shared instance stop completes");
}
