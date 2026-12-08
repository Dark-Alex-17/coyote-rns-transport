// A remote link cost stays while its destination has a path or a registered output
// destination, whichever way the path goes. An announce whose path is accepted registers
// the output destination, so the cases without one remove it by hand.

async fn stamped_destination_with_cost(keep_output: bool) -> (Transport, AddressHash, AddressHash) {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    let destination = packet.destination;
    feed_stamped_fixture(&transport, iface, &packet).await;
    assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));
    if !keep_output {
        let removed = transport.get_handler().lock().await.single_out_destinations.remove(&destination);
        assert!(removed.is_some(), "the announce whose path was accepted registered an output");
    }
    (transport, iface, destination)
}

#[tokio::test]
async fn expiring_the_path_keeps_the_link_cost_only_for_an_output_destination() {
    for keep_output in [true, false] {
        let (transport, _, destination) = stamped_destination_with_cost(keep_output).await;

        assert!(transport.expire_path(&destination).await);

        let expected = keep_output.then(stamp_fixture_lr_cost);
        assert_eq!(transport.remote_link_cost(&destination).await, expected, "{keep_output}");
    }
}

#[tokio::test]
async fn expiring_paths_via_a_transport_keeps_the_link_cost_only_for_an_output_destination() {
    for keep_output in [true, false] {
        let (transport, _, destination) = stamped_destination_with_cost(keep_output).await;
        let via =
            transport.get_handler().lock().await.path_table.get(&destination).expect("path").received_from;

        assert_eq!(transport.expire_paths_via(&AddressHash::new_from_rand(OsRng)).await, 0);
        assert_eq!(
            transport.remote_link_cost(&destination).await,
            Some(stamp_fixture_lr_cost()),
            "an unrelated transport's paths leave the cost alone"
        );

        assert_eq!(transport.expire_paths_via(&via).await, 1);
        let expected = keep_output.then(stamp_fixture_lr_cost);
        assert_eq!(transport.remote_link_cost(&destination).await, expected, "{keep_output}");
    }
}

#[tokio::test]
async fn shared_instance_disconnect_keeps_the_link_cost_only_for_an_output_destination() {
    for keep_output in [true, false] {
        let (transport, iface, destination) = stamped_destination_with_cost(keep_output).await;
        transport.get_handler().lock().await.config.connected_to_shared_instance = true;
        assert!(transport.iface_manager().lock().await.set_shared_instance(iface, true));
        let consumer = super::links::SharedInstanceReconnectConsumer {
            handler: transport.get_handler(),
            iface_manager: transport.iface_manager(),
            cancel: tokio_util::sync::CancellationToken::new(),
            name: "stamp-policy".to_string(),
            tasks: transport.shared_instance_tasks.clone(),
            stamps: transport.announce_emitter.clone(),
            iface,
            reconnect_wait: Duration::ZERO,
            disconnect_reasons: false,
            tunnel_synthesis: false,
        };
        let (reconnects_tx, reconnects) = tokio::sync::mpsc::channel(1);
        let (connects_tx, connects) = tokio::sync::mpsc::channel(1);
        let (disconnects_tx, disconnects) = tokio::sync::mpsc::channel(1);
        let (dial_failures_tx, dial_failures) = tokio::sync::mpsc::channel(1);
        disconnects_tx
            .send((iface, DisconnectReason::PeerClosed))
            .await
            .expect("queue the disconnect");
        drop(reconnects_tx);

        timeout(
            Duration::from_secs(5),
            consumer.run(reconnects, connects, disconnects, dial_failures, None, None),
        )
        .await
        .expect("the consumer serves the disconnect and exits on the closed reconnect channel");
        drop((connects_tx, disconnects_tx, dial_failures_tx));

        assert!(transport.get_handler().lock().await.path_table.get(&destination).is_none());
        let expected = keep_output.then(stamp_fixture_lr_cost);
        assert_eq!(transport.remote_link_cost(&destination).await, expected, "{keep_output}");
    }
}

#[tokio::test]
async fn stale_path_cleanup_keeps_the_link_cost_only_for_an_output_destination() {
    for keep_output in [true, false] {
        let (transport, iface, destination) = stamped_destination_with_cost(keep_output).await;
        // `remove_stale` times out a path whose interface the manager no longer knows,
        // whatever its age, which the periodic tick can be made to see without a clock.
        assert!(transport.iface_manager().lock().await.stop_interface(iface));

        super::jobs::handle_cleanup(transport.get_handler().lock().await).await;

        assert!(!transport.has_path(&destination).await, "{keep_output}");
        let expected = keep_output.then(stamp_fixture_lr_cost);
        assert_eq!(transport.remote_link_cost(&destination).await, expected, "{keep_output}");
    }
}
