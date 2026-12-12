// A remote link cost stays while its destination has a path or a registered output
// destination, whichever way the path goes. An announce whose path is accepted registers
// the output destination; the cases without one deregister it and replay the announce,
// whose path refresh is refused while its cost is recorded against the path that stays.

async fn stamped_destination_with_cost(keep_output: bool) -> (Transport, AddressHash, AddressHash) {
    let (transport, iface) = stamp_policy_transport(StampPolicy::python_1_6_2()).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    let destination = packet.destination;
    feed_stamped_fixture(&transport, iface, &packet).await;
    assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));
    if !keep_output {
        assert!(
            transport.deregister_destination(&destination).await,
            "the accepted announce registered an output"
        );
        assert_eq!(transport.remote_link_cost(&destination).await, None);
        assert!(transport.has_path(&destination).await, "deregistering leaves the path");

        feed_stamped_fixture(&transport, iface, &packet).await;
        assert!(!transport.knows_destination(&destination).await, "the replay registers no output");
        assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));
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
        let via = transport
            .get_handler()
            .lock()
            .await
            .path_table
            .get(&destination)
            .expect("path")
            .received_from;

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

/// The number of remembered link costs, each checked to belong to a destination with a
/// path or an output destination.
async fn checked_link_cost_count(transport: &Transport) -> usize {
    let handler = transport.get_handler();
    let handler = handler.lock().await;
    for destination in handler.remote_link_costs.keys() {
        assert!(
            handler.single_out_destinations.contains_key(destination)
                || handler.path_table.get(destination).is_some(),
            "{destination} has neither a path nor an output destination"
        );
    }
    handler.remote_link_costs.len()
}

#[tokio::test]
async fn announced_link_costs_stay_bounded_by_known_destinations_across_cleanup() {
    const ANNOUNCERS: usize = 64;
    let (transport, iface) = stamp_policy_transport(cost_zero_policy().with_emit(false)).await;
    let mut destinations = Vec::new();
    for _ in 0..ANNOUNCERS {
        let mut remote = SingleInputDestination::new(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("probe", "growth"),
        );
        let packet =
            remote.announce(OsRng, Some(&cost_zero_stamped_app_data(b"growth"))).expect("announce");
        feed_stamped_fixture(&transport, iface, &packet).await;
        destinations.push(packet.destination);
    }
    assert_eq!(checked_link_cost_count(&transport).await, ANNOUNCERS);

    assert!(transport.iface_manager().lock().await.stop_interface(iface));
    super::jobs::handle_cleanup(transport.get_handler().lock().await).await;
    for destination in &destinations {
        assert!(!transport.has_path(destination).await, "cleanup removed the paths");
    }
    assert_eq!(
        checked_link_cost_count(&transport).await,
        ANNOUNCERS,
        "the output destinations remain"
    );

    let (first, rest) = destinations.split_at(ANNOUNCERS / 2);
    for destination in first {
        assert!(transport.deregister_destination(destination).await);
    }
    assert_eq!(checked_link_cost_count(&transport).await, ANNOUNCERS / 2);
    for destination in rest {
        assert!(transport.deregister_destination(destination).await);
    }
    assert_eq!(checked_link_cost_count(&transport).await, 0);
}
