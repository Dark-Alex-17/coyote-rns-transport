// Stamped links between two Rust transports over loopback TCP: the initiator grinds its
// link request key before sending (`RNS/Link.py:319-372`) and the responder, enforcing
// link request stamps, proves the request only when the key meets the destination's link
// cost (`RNS/Link.py:189-198`). The announce carries no stamp block, so the initiator
// grinds at its policy's default link cost. Helpers come from the sibling `tests_parts`
// files.

const STAMPED_LOOPBACK_LINK_COST: f64 = 8.0;
/// How long a refused request is watched for an activation.
const STAMPED_LOOPBACK_REFUSED_WINDOW: Duration = Duration::from_secs(2);

/// A listener enforcing link request stamps and hosting a destination at `link_cost`,
/// and a connector that has learned the destination and grinds link requests at
/// [`STAMPED_LOOPBACK_LINK_COST`].
#[deny(clippy::await_holding_invalid_type)]
async fn stamped_loopback_pair(
    name: &str,
    link_cost: f64,
) -> (LoopbackListener, LoopbackConnector, DestinationDesc) {
    let listener = listener(&format!("{name}-listener"), TcpClient::DEFAULT_MTU).await;
    let enforcing = StampPolicy::disabled().with_enforce_link_requests(true);
    set_stamp_policy(&listener.transport, enforcing).await;
    let mut connector =
        connector(&format!("{name}-connector"), listener.port, TcpClient::DEFAULT_MTU).await;
    let grinding = StampPolicy::disabled()
        .with_emit(true)
        .with_default_link_cost(STAMPED_LOOPBACK_LINK_COST)
        .expect("a finite link cost");
    set_stamp_policy(&connector.transport, grinding).await;
    listener.await_accepted_connections(1).await;

    let (destination, desc) =
        register_in_destination(&listener.transport, "loopback", "stamped").await;
    destination.lock().await.set_link_cost(link_cost).expect("a link cost");
    let learned = learn_announce(&mut connector.announces, &desc.address_hash).await;
    (listener, connector, learned)
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_stamped_link_request_activates_at_an_enforcing_rust_responder() {
    let (listener, connector, desc) =
        stamped_loopback_pair("stamped-link", STAMPED_LOOPBACK_LINK_COST).await;
    let mut in_events = listener.transport.in_link_events();

    let (link, link_id) = open_link(&connector.transport, desc).await;

    let activated =
        await_event(&mut in_events, |event| matches!(event.event, LinkEvent::Activated)).await;
    assert_eq!(activated.id, link_id, "both ends share one link id");
    assert_eq!(link.lock().await.stamp_cost(), Some(STAMPED_LOOPBACK_LINK_COST));
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn an_understamped_link_request_never_activates_at_an_enforcing_rust_responder() {
    // A key ground at cost 8 meets the cap by chance once in 2^32 requests.
    let (listener, connector, desc) =
        stamped_loopback_pair("understamped-link", f64::from(LINK_COST_CAP)).await;
    let mut out_events = connector.transport.out_link_events();

    let link = connector.transport.link(desc).await.expect("a stamped link request is sent");
    let link_id = *link.lock().await.id();

    let activated = timeout(STAMPED_LOOPBACK_REFUSED_WINDOW, async {
        loop {
            match out_events.recv().await {
                Ok(event) if event.id == link_id && matches!(event.event, LinkEvent::Activated) => {
                    return;
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => panic!("link event channel closed"),
            }
        }
    })
    .await;
    assert!(activated.is_err(), "the responder proved an understamped request");
    assert_eq!(link.lock().await.stamp_cost(), Some(STAMPED_LOOPBACK_LINK_COST));
    assert_eq!(link.lock().await.status(), LinkStatus::Pending);
    let registered = listener.transport.get_handler().lock().await.in_links.contains_key(&link_id);
    assert!(!registered, "a refused request registers no in-link");
}
