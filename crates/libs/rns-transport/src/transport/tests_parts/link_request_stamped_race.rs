// What `link` and `restart_link` grind at and do when the route, the out link or the
// destination's grind changes while a stamped link request key is ground. The grind
// probe on `LinkGrinds` records each cost and parks a grind once it ends.

/// Drives `call` until its grind has ended and is parked at the probe's gate.
async fn until_parked<F: std::future::Future + Unpin>(transport: &Transport, call: &mut F) {
    timeout(SENT_WITHIN, async {
        tokio::select! {
            _ = call => panic!("the call returned before its grind was parked"),
            () = transport.link_grinds.probe.parked() => {}
        }
    })
    .await
    .expect("a grind is parked");
}

async fn set_broadcast(transport: &Transport, broadcast: bool) {
    transport.get_handler().lock().await.config.set_broadcast(broadcast);
}

async fn destination_is_free(transport: &Transport, destination: &AddressHash) -> bool {
    let turn = timeout(QUIET_WINDOW, transport.link_grinds.claim_or_wait(*destination, &transport.cancel));
    matches!(turn.await, Ok(LinkGrindTurn::Owner(_)))
}

#[tokio::test]
async fn a_link_to_a_destination_announcing_cost_100_grinds_at_the_link_cost_cap() {
    let policy = timed_link_policy(MIN_STAMP_TIMEOUT);
    let (transport, _channel) = stamped_link_transport("stamped-clamp-link", policy).await;
    let destination = unknown_remote_destination();
    remember_link_cost(&transport, destination, 100.0).await;

    let result = transport.link(destination).await;

    assert!(matches!(result, Err(RnsError::StampUnavailable)), "{:?}", result.err());
    assert_eq!(transport.link_grinds.probe.costs(), [f64::from(LINK_COST_CAP)]);
}

#[tokio::test]
async fn a_restart_for_a_destination_announcing_cost_100_grinds_at_the_link_cost_cap() {
    let policy = timed_link_policy(SENT_WITHIN);
    let (transport, _channel) = stamped_link_transport("stamped-clamp-restart", policy).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    set_stamp_policy(&transport, timed_link_policy(MIN_STAMP_TIMEOUT)).await;
    remember_link_cost(&transport, destination, 100.0).await;

    let result = transport.restart_link(&link).await;

    assert!(matches!(result, Err(RnsError::StampUnavailable)), "{result:?}");
    assert_eq!(transport.link_grinds.probe.costs(), [CHEAP_LINK_COST, f64::from(LINK_COST_CAP)]);
}

#[tokio::test]
async fn a_restart_leaves_its_link_untouched_when_a_link_replaces_it_during_the_grind() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-replaced-mid-grind", cheap_link_policy()).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    let request = sent_link_request(&mut channel).await;
    link.lock().await.close();
    transport.link_grinds.probe.hold();
    let restart = transport.restart_link(&link);
    tokio::pin!(restart);
    until_parked(&transport, &mut restart).await;

    remember_link_cost(&transport, destination, 0.0).await;
    let newer = transport.link(destination).await.expect("a plain link replaces the closed one");
    let newer_request = sent_link_request(&mut channel).await;
    transport.link_grinds.probe.release();

    timeout(SENT_WITHIN, restart).await.expect("the restart returns").expect("restart");
    assert_eq!(LinkId::from(&newer_request), *newer.lock().await.id());
    let kept = out_link(&transport, &destination.address_hash).await.expect("a link is kept");
    assert!(Arc::ptr_eq(&kept, &newer), "the newer link is kept");
    assert_eq!(link.lock().await.status(), LinkStatus::Closed, "the replaced link is not restarted");
    assert_eq!(*link.lock().await.id(), LinkId::from(&request), "the replaced link keeps its id");
    no_link_request(&mut channel).await;
}

#[tokio::test]
async fn a_link_whose_path_goes_during_the_grind_sends_nothing_and_frees_the_destination() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-path-gone-link", cheap_link_policy()).await;
    let destination = unknown_remote_destination();
    transport.link_grinds.probe.hold();
    let link = transport.link(destination);
    tokio::pin!(link);
    until_parked(&transport, &mut link).await;

    set_broadcast(&transport, false).await;
    transport.link_grinds.probe.release();

    let result = timeout(SENT_WITHIN, link).await.expect("the link call returns");
    assert!(matches!(result, Err(RnsError::NoPath)), "{:?}", result.err());
    no_link_request(&mut channel).await;
    assert!(out_link(&transport, &destination.address_hash).await.is_none(), "no link is kept");
    assert!(destination_is_free(&transport, &destination.address_hash).await);
}

#[tokio::test]
async fn a_restart_whose_path_goes_during_the_grind_leaves_the_link_and_frees_the_destination() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-path-gone-restart", cheap_link_policy()).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    let request = sent_link_request(&mut channel).await;
    transport.link_grinds.probe.hold();
    let restart = transport.restart_link(&link);
    tokio::pin!(restart);
    until_parked(&transport, &mut restart).await;

    set_broadcast(&transport, false).await;
    transport.link_grinds.probe.release();

    let result = timeout(SENT_WITHIN, restart).await.expect("the restart returns");
    assert!(matches!(result, Err(RnsError::NoPath)), "{result:?}");
    no_link_request(&mut channel).await;
    assert_eq!(*link.lock().await.id(), LinkId::from(&request), "the link id is kept");
    assert!(destination_is_free(&transport, &destination.address_hash).await);
}

#[tokio::test]
async fn a_link_waiting_on_a_failed_restart_grinds_its_own_key() {
    let policy = timed_link_policy(SENT_WITHIN);
    let (transport, mut channel) = stamped_link_transport("stamped-restart-waiter", policy).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    sent_link_request(&mut channel).await;
    link.lock().await.close();
    set_stamp_policy(&transport, timed_link_policy(MIN_STAMP_TIMEOUT)).await;
    remember_link_cost(&transport, destination, 100.0).await;
    transport.link_grinds.probe.hold();
    let restart = transport.restart_link(&link);
    tokio::pin!(restart);
    until_parked(&transport, &mut restart).await;

    set_stamp_policy(&transport, timed_link_policy(SENT_WITHIN)).await;
    remember_link_cost(&transport, destination, CHEAP_LINK_COST).await;
    let waiting = transport.link(destination);
    tokio::pin!(waiting);
    assert!(timeout(QUIET_WINDOW, &mut waiting).await.is_err(), "the link call waits on the restart");
    transport.link_grinds.probe.release();

    let restarted = timeout(SENT_WITHIN, restart).await.expect("the restart returns");
    assert!(matches!(restarted, Err(RnsError::StampUnavailable)), "{restarted:?}");
    let newer = timeout(SENT_WITHIN, waiting).await.expect("the link call returns").expect("link");
    assert!(!Arc::ptr_eq(&newer, &link), "the waiting call opens its own link");
    assert_eq!(newer.lock().await.stamp_cost(), Some(CHEAP_LINK_COST));
    assert!(request_stamp_valid(&sent_link_request(&mut channel).await, CHEAP_LINK_COST));
    assert_eq!(
        transport.link_grinds.probe.costs(),
        [CHEAP_LINK_COST, f64::from(LINK_COST_CAP), CHEAP_LINK_COST]
    );
}
