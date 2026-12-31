const CONCURRENT_LINK_CALLS: usize = 4;
/// How long the peer is watched for a second accepted link after the shared
/// one activates; a duplicate request would be proved within it.
const DUPLICATE_LINK_WINDOW: Duration = Duration::from_secs(3);

/// Four `Transport::link` calls to the peer, started together on worker
/// threads, share one link: each returns the same link, it activates and
/// carries a packet each way, and the peer accepts exactly one link from
/// Rust. The peer announces a link cost of 0, so the requests carry a plain
/// key: stamped requests to one destination already wait for one grind.
/// Python proves every valid link request as a new link
/// (RNS/Destination.py:548-551, RNS/Link.py:190-232), so a duplicate request
/// would show up as a second `link_established`.
async fn run_concurrent_links_share_one_link(topology: Topology) {
    let rnsd = Rnsd16::spawn("concurrent-links", topology).await;
    let mut rust = RustNode::new("rns16-concurrent-links").await;
    let peer =
        Peer::spawn(&rnsd, &rust, PeerOptions { link_cost: Some(0.0), ..Default::default() }).await;
    let mut out_events = rust.transport.out_link_events();
    rnsd.wait_for_path(peer.hash).await;
    rust.attach(&rnsd, topology, None).await;
    let python = rust.resolve(peer.hash).await;
    let desc = python.destination.lock().await.desc;

    let rust = Arc::new(rust);
    let start = Arc::new(tokio::sync::Barrier::new(CONCURRENT_LINK_CALLS));
    let calls: Vec<_> = (0..CONCURRENT_LINK_CALLS)
        .map(|_| {
            let rust = rust.clone();
            let start = start.clone();
            tokio::spawn(async move {
                start.wait().await;
                rust.transport.link(desc).await
            })
        })
        .collect();
    let mut links = Vec::with_capacity(CONCURRENT_LINK_CALLS);
    for call in calls {
        links.push(call.await.expect("link task joins").expect("Rust link request sent"));
    }
    for link in &links[1..] {
        assert!(Arc::ptr_eq(&links[0], link), "every concurrent link() call returns the same link");
    }
    let link_id = *links[0].lock().await.id();
    wait_link_activated(&mut out_events, "the shared link", link_id).await;
    echo_round_trip(&rust, &peer, &mut out_events, link_id, b"shared link").await;

    tokio::time::sleep(DUPLICATE_LINK_WINDOW).await;
    let accepted: Vec<Value> = peer
        .events("link_established")
        .into_iter()
        .filter(|event| event["initiator"] == false)
        .collect();
    assert_eq!(accepted.len(), 1, "the peer accepts one link from Rust: {accepted:?}");
    assert_eq!(accepted[0]["link_id"], hex::encode(link_id.as_slice()).as_str());
}
