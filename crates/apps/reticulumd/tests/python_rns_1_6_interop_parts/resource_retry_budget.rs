const RETRY_BUDGET_RESOURCE_SIZE: usize = 64 * 1024;
const RETRY_BUDGET_LIMIT: u8 = 3;
// The request that accepts the advertisement counts as one retry, so a
// budget spent over the life of the transfer runs out after
// `RETRY_BUDGET_LIMIT - 1` timeouts, well short of this many.
const RETRY_BUDGET_DROPPED_REQUESTS: usize = 2 * RETRY_BUDGET_LIMIT as usize;

/// Rust dials the peer, which sends a resource and ignores some of the
/// Rust receiver's part requests, never two in a row, so each costs one
/// timeout and an answered retry. Rust holds a retry budget below the
/// number of timeouts and still completes the transfer, because a new part
/// restores the whole budget as `Resource.receive_part` does
/// (RNS/Resource.py:847-852).
async fn run_resource_retry_budget_resets_on_new_parts(topology: Topology) {
    let rnsd = Rnsd16::spawn("retry-budget", topology).await;
    let mut rust = RustNode::new_with_config("rns16-retry-budget", |config| {
        config.set_resource_retry_interval_secs(1);
        config.set_resource_retry_limit(RETRY_BUDGET_LIMIT);
    })
    .await;
    let peer = Peer::spawn(
        &rnsd,
        &rust,
        PeerOptions {
            send_resource_size: RETRY_BUDGET_RESOURCE_SIZE,
            drop_part_requests: RETRY_BUDGET_DROPPED_REQUESTS,
            ..Default::default()
        },
    )
    .await;
    let mut out_events = rust.transport.out_link_events();
    let mut resource_events = rust.transport.resource_events();
    rnsd.wait_for_path(peer.hash).await;
    rust.attach(&rnsd, topology, None).await;
    let python = rust.resolve(peer.hash).await;

    let desc = python.destination.lock().await.desc;
    let link = rust.transport.link(desc).await.expect("Rust link request sent");
    let link_id = *link.lock().await.id();
    let link_hex = hex::encode(link_id.as_slice());
    wait_link_activated(&mut out_events, "the Rust-dialled link", link_id).await;

    let outcome = next_event(&mut resource_events, "the peer's resource", TRANSFER, |event| {
        if event.link_id != link_id {
            return None;
        }
        match event.kind {
            ResourceEventKind::Complete(complete) => Some(Ok(complete.data)),
            ResourceEventKind::InboundFailed(failure) => Some(Err(failure)),
            _ => None,
        }
    })
    .await;
    let received = outcome.unwrap_or_else(|failure| {
        panic!("the Rust receiver failed the transfer: {failure:?}");
    });
    let sent = peer
        .wait_event("the peer's resource conclusion", "resource_sent", STEP, |event| {
            event["link_id"] == link_hex.as_str()
        })
        .await;
    assert_eq!(received.len(), RETRY_BUDGET_RESOURCE_SIZE);
    assert_eq!(sent["sha256"], sha256_hex(&received).as_str(), "{sent}");

    let dropped = peer.events("part_request_dropped");
    assert_eq!(
        dropped.len(),
        RETRY_BUDGET_DROPPED_REQUESTS,
        "the peer should have ignored every part request it was asked to: {dropped:?}"
    );
}
