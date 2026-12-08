// The transport's own announce stamping with nothing done ahead for it: no registration
// grind for a dropped announce to join, and no stamp set by hand for two Python 1.6.2
// transports to exchange. The fixtures live in `announce_emit_transport.rs`, which shares
// this tests module.

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn dropped_send_announce_of_an_unregistered_destination_still_grinds_and_sends() {
    let gate = GatedGrind::default();
    let transport =
        emitting_transport("emit-dropped-unregistered", StampPolicy::python_1_6_2(), gate.grind());
    let mut channel = capture_iface(&transport).await;
    let destination = Arc::new(Mutex::new(emit_fixture_destination()));

    let waited =
        timeout(Duration::from_millis(50), transport.send_announce(&destination, None)).await;
    assert!(waited.is_err(), "send_announce waits for the stamp");
    gate.wait_for_calls(1).await;
    // Registered only after the drop, so the dropped call alone started the grind. Without
    // it the announce would be for a destination this node does not own, which the
    // broadcast policy blocks on every interface (`iface_runtime.rs`).
    transport.register_destination(emit_fixture_destination()).await;
    gate.release();

    let packet = next_announce(&mut channel, EMIT_WAIT).await.expect("the announce is sent");
    assert!(stamp_value_of(&packet).is_some(), "the announce carries the stamp");
    wait_for_stamp(&destination).await;
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));
    assert_eq!(gate.calls(), 1, "the registration joined the grind the dropped announce started");
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn two_python_1_6_2_transports_interoperate_through_the_grind_alone() {
    let gate = GatedGrind::default();
    gate.release();
    let (listener_transport, connector_transport, mut announces) =
        python_1_6_2_pair("emit-interop-ground", gate.grind()).await;

    let destination = listener_transport.register_destination(emit_fixture_destination()).await;
    let address = destination.lock().await.desc.address_hash;
    listener_transport
        .try_send_announce(&destination, Some(b"ground"))
        .await
        .expect("the announce is sent once the stamp is ground");
    let desc = learn_announce(&mut announces, &address).await;
    assert_eq!(desc.address_hash, address, "the enforcing peer accepts the ground stamp");
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));
    assert_eq!(gate.calls(), 1);

    timeout(STOP_TIMEOUT, connector_transport.stop()).await.expect("connector stop");
    timeout(STOP_TIMEOUT, listener_transport.stop()).await.expect("listener stop");
}
