// The remaining path removal sites follow the same retention rule as
// `remote_link_cost_retention.rs`: the cost stays while the destination has a path or
// a registered output destination.

const SITE_LINK_COST: f64 = 1.0;

/// Synthetic: gives `destination` a remembered link cost, and an output destination
/// when `keep_output`, by writing the handler maps directly instead of feeding an
/// announce, so the path can be any shape the site needs.
fn remember_site_link_cost(
    handler: &mut TransportHandler,
    destination: DestinationDesc,
    keep_output: bool,
) {
    handler.record_remote_link_cost(destination.address_hash, Some(SITE_LINK_COST));
    if keep_output {
        let output = crate::destination::SingleOutputDestination::new(
            destination.identity,
            destination.name,
        );
        handler.single_out_destinations.insert(destination.address_hash, Arc::new(Mutex::new(output)));
    }
}

#[tokio::test]
async fn blackholing_an_identity_keeps_the_link_cost_of_its_output_destination() {
    let (transport, _, destination) = stamped_destination_with_cost(true).await;
    let identity = transport.get_handler().lock().await.single_out_destinations[&destination]
        .lock()
        .await
        .identity
        .address_hash;

    assert_eq!(transport.set_identity_blackholed(identity, true).await, 1);

    assert!(!transport.has_path(&destination).await);
    assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));
}

#[tokio::test]
async fn blackholing_an_identity_without_an_output_destination_keeps_its_path_and_cost() {
    let (transport, _, destination) = stamped_destination_with_cost(false).await;
    let (_, packet) = stamp_fixture_announce("stamped");
    let identity = DestinationAnnounce::validate(&packet)
        .expect("fixture announce validates")
        .destination
        .identity
        .address_hash;

    assert_eq!(transport.expire_paths_for_identity(&identity).await, 0);
    assert_eq!(transport.set_identity_blackholed(identity, true).await, 0);

    assert!(transport.has_path(&destination).await, "only output destinations are matched");
    assert_eq!(transport.remote_link_cost(&destination).await, Some(stamp_fixture_lr_cost()));
}

#[tokio::test]
async fn link_table_cleanup_expiring_the_path_keeps_the_link_cost_only_for_an_output_destination()
{
    for keep_output in [true, false] {
        let local_identity = PrivateIdentity::new_from_rand(OsRng);
        let mut config = TransportConfig::new("link-table-retention", &local_identity, true);
        config.set_retransmit(true);
        config.set_link_proof_timeout_secs(0);
        let transport = Transport::new(config);
        let handler = transport.get_handler();
        let mut channel = transport.iface_manager().lock().await.new_channel_with_role_and_mode(
            16,
            crate::iface::IfaceRole::Unicast,
            crate::iface::InterfaceMode::Full,
        );
        let iface = *channel.address();
        let destination = SingleInputDestination::new(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("lxmf", "delivery"),
        );
        let destination_hash = destination.desc.address_hash;
        let next_hop = AddressHash::new_from_rand(OsRng);
        {
            let mut guard = handler.lock().await;
            assert!(guard.path_table.restore_tunnel_path(
                destination_hash,
                next_hop,
                1,
                iface,
                Hash::new_from_slice(b"packet"),
                std::time::Instant::now(),
            ));
            remember_site_link_cost(&mut guard, destination.desc, keep_output);
        }
        let (link_events, _) = tokio::sync::broadcast::channel(4);
        let mut request = Link::new(destination.desc, link_events).request();
        request.header.hops = 2;
        handle_link_request_as_intermediate(iface, next_hop, iface, &request, handler.lock().await)
            .await;
        let _forwarded = timeout(Duration::from_millis(200), channel.tx_channel.recv())
            .await
            .expect("the link request is forwarded")
            .expect("tx channel open");
        handler.lock().await.config.set_transport_enabled(false);
        tokio::time::sleep(Duration::from_millis(1)).await;

        super::jobs::handle_link_table_cleanup(handler.lock().await).await;

        assert!(handler.lock().await.path_table.get(&destination_hash).is_none(), "{keep_output}");
        let expected = keep_output.then_some(SITE_LINK_COST);
        assert_eq!(transport.remote_link_cost(&destination_hash).await, expected, "{keep_output}");
    }
}

#[tokio::test]
async fn a_timed_out_pending_link_expiring_the_path_keeps_the_link_cost_only_for_an_output_destination(
) {
    for keep_output in [true, false] {
        let local_identity = PrivateIdentity::new_from_rand(OsRng);
        let transport =
            Transport::new(TransportConfig::new("check-links-retention", &local_identity, true));
        let handler = transport.get_handler();
        let mut channel = transport.iface_manager().lock().await.new_channel(16);
        let iface = *channel.address();
        let destination = SingleInputDestination::new(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("lxmf", "delivery"),
        );
        let destination_hash = destination.desc.address_hash;
        {
            let mut guard = handler.lock().await;
            assert!(guard.path_table.restore_tunnel_path(
                destination_hash,
                destination_hash,
                1,
                iface,
                Hash::new_from_slice(b"packet"),
                std::time::Instant::now(),
            ));
            remember_site_link_cost(&mut guard, destination.desc, keep_output);
        }
        let link = transport.link(destination.desc).await.expect("link request sent");
        let _request = timeout(Duration::from_millis(200), channel.tx_channel.recv())
            .await
            .expect("the link request is queued")
            .expect("tx channel open");
        link.lock()
            .await
            .set_establishment_start_for_test(std::time::Instant::now() - Duration::from_secs(60));

        super::jobs::handle_check_links(handler.lock().await).await;

        assert!(handler.lock().await.path_table.get(&destination_hash).is_none(), "{keep_output}");
        let expected = keep_output.then_some(SITE_LINK_COST);
        assert_eq!(transport.remote_link_cost(&destination_hash).await, expected, "{keep_output}");
    }
}
