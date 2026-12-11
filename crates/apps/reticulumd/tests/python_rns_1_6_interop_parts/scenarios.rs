/// The peer announces before the Rust transport attaches, so Rust can only
/// learn that destination by asking: rnsd answers the path request from its
/// path table with the cached announce, app data included
/// (RNS/Transport.py:4025-4061). rnsd hands a Rust announce on to its local
/// clients at once (RNS/Transport.py:2775-2790). An announce from a local
/// client marks its path responsive, so the RPC row reads `STATE_RESPONSIVE`
/// (RNS/Transport.py:2854, RNS/Reticulum.py:2057).
async fn run_announce_path_and_app_data(topology: Topology) {
    let rnsd = Rnsd16::spawn("announce", topology).await;
    let mut rust = RustNode::new("rns16-announce").await;
    let python_app_data = lxmf_app_data(&"Python RNS 1.6 peer ".repeat(9), 8);
    let rust_app_data = lxmf_app_data(&"Coyote RNS transport ".repeat(9), 16);
    let peer =
        Peer::spawn(&rnsd, &rust, PeerOptions { app_data: &python_app_data, ..Default::default() })
            .await;

    let (endpoint, key) = rnsd.rpc();
    let row = tokio::time::timeout(STEP, async {
        loop {
            let rows = path_table(&endpoint, &key, None, RPC_CALL).await.expect("path_table");
            if let Some(row) = rows.into_iter().find(|row| row.hash == peer.hash) {
                return row;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("rnsd path_table never listed the peer {}", peer.hex));
    assert_eq!(row.state, Some(PathState::Responsive), "{row:?}");

    // rnsd rebroadcasts a local client's announce once, on its next jobs
    // pass (RNS/Transport.py:2727-2731,1012); a Rust transport attached
    // before then would hear it unrequested.
    let rebroadcast = format!("Rebroadcasting announce for <{}>", peer.hex);
    rnsd.process
        .log
        .wait_for("rnsd rebroadcasting the peer's announce", STEP, |log| {
            log.contains(&rebroadcast).then_some(())
        })
        .await;
    rust.attach(&rnsd, topology, None).await;
    let answer = rust.resolve(peer.hash).await;
    assert!(answer.is_path_response, "the peer's announce reached Rust unrequested");
    assert_eq!(answer.app_data.as_slice(), python_app_data.as_slice());

    let heard = rust.announce_until_heard(&peer, &rust_app_data).await;
    assert_eq!(heard["hash"], rust.hex.as_str());
}

/// Rust dials the peer and the peer dials Rust, each link carrying a packet
/// each way, then `Transport::restart_link` sends the Rust link's request
/// again under a new key, which the peer accepts as a second link.
async fn run_links_both_ways_and_restart(topology: Topology) {
    let rnsd = Rnsd16::spawn("links", topology).await;
    let mut rust = RustNode::new("rns16-links").await;
    let peer = Peer::spawn(&rnsd, &rust, PeerOptions { dial: true, ..Default::default() }).await;
    let mut out_events = rust.transport.out_link_events();
    let mut in_events = rust.transport.in_link_events();
    rust.attach(&rnsd, topology, None).await;
    let python = rust.resolve(peer.hash).await;
    rust.announce_until_heard(&peer, &[]).await;

    let desc = python.destination.lock().await.desc;
    let link = rust.transport.link(desc).await.expect("Rust link request sent");
    let link_id = *link.lock().await.id();
    wait_link_activated(&mut out_events, "the Rust-dialled link", link_id).await;
    echo_round_trip(&rust, &peer, &mut out_events, link_id, b"rust-dialled link").await;

    let python_link = next_event(&mut in_events, "the peer-dialled link", STEP, |event| {
        matches!(event.event, LinkEvent::Activated).then_some(event.id)
    })
    .await;
    wait_link_data(&mut in_events, "the peer's first packet", python_link, python_link.as_slice())
        .await;
    let python_link_hex = hex::encode(python_link.as_slice());
    peer.wait_event("the peer's own link", "link_established", STEP, |event| {
        event["initiator"] == true && event["link_id"] == python_link_hex.as_str()
    })
    .await;

    rust.transport.restart_link(&link).await.expect("restart_link");
    let restarted = *link.lock().await.id();
    assert_ne!(restarted, link_id, "a restarted link request carries a new key");
    wait_link_activated(&mut out_events, "the restarted link", restarted).await;
    let accepted = peer
        .wait_events("both Rust-dialled links", "link_established", 2, STEP, |event| {
            event["initiator"] == false
        })
        .await;
    assert_eq!(accepted[0]["link_id"], hex::encode(link_id.as_slice()).as_str());
    assert_eq!(accepted[1]["link_id"], hex::encode(restarted.as_slice()).as_str());
    echo_round_trip(&rust, &peer, &mut out_events, restarted, b"restarted link").await;
}

async fn echo_round_trip(
    rust: &RustNode,
    peer: &Peer,
    out_events: &mut broadcast::Receiver<LinkEventData>,
    link_id: AddressHash,
    payload: &[u8],
) {
    rust.transport.send_to_out_links(&peer.hash, payload).await;
    wait_link_data(out_events, "the peer's echo", link_id, payload).await;
}
