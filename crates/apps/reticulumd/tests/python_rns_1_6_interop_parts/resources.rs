const RESOURCE_SIZE: usize = 64 * 1024;
// Python indexes a hashmap update by a fixed segment of 74 hashes, not by the
// link (RNS/Resource.py:1280), and at a 300-byte MTU one update carries at
// most 46 hashes (RNS/Packet.py:245 refuses a larger one), so only a
// single-segment resource crosses. About 32 parts of 264 bytes
// (RNS/Resource.py:346) fit one segment and still overflow the advert.
const SMALL_MTU_RESOURCE_SIZE: usize = 8 * 1024;

/// Rust dials the peer, which sends a resource once the link is up; Rust
/// then sends one back. With `mtu`, the link is held to that MTU, and at 300
/// bytes (an MDU of 223, RNS/Link.py:626) neither side's advert fits a
/// hashmap segment, so both are sent with an empty `m` and the receiver asks
/// for the hashmap with `HASHMAP_IS_EMPTY` (RNS/Resource.py:142, :1375-1379).
async fn run_resources_both_ways(topology: Topology, mtu: Option<usize>) {
    let size = if mtu.is_some() { SMALL_MTU_RESOURCE_SIZE } else { RESOURCE_SIZE };
    let rnsd = Rnsd16::spawn("resources", topology).await;
    let mut rust = RustNode::new("rns16-resources").await;
    let peer =
        Peer::spawn(&rnsd, &rust, PeerOptions { send_resource_size: size, ..Default::default() })
            .await;
    let mut out_events = rust.transport.out_link_events();
    let mut resource_events = rust.transport.resource_events();
    rnsd.wait_for_path(peer.hash).await;
    rust.attach(&rnsd, topology, mtu).await;
    let python = rust.resolve(peer.hash).await;

    let desc = python.destination.lock().await.desc;
    let link = rust.transport.link(desc).await.expect("Rust link request sent");
    let link_id = *link.lock().await.id();
    let link_hex = hex::encode(link_id.as_slice());
    wait_link_activated(&mut out_events, "the Rust-dialled link", link_id).await;
    let established = peer
        .wait_event("the peer accepting the link", "link_established", STEP, |event| {
            event["link_id"] == link_hex.as_str()
        })
        .await;
    if let Some(mtu) = mtu {
        assert_eq!(link.lock().await.link_mtu(), mtu, "Rust link MTU");
        assert_eq!(established["mtu"], mtu, "peer link MTU: {established}");
    }

    let received = next_event(&mut resource_events, "the peer's resource", TRANSFER, |event| {
        match event.kind {
            ResourceEventKind::Complete(complete) if event.link_id == link_id => {
                Some(complete.data)
            }
            _ => None,
        }
    })
    .await;
    let sent = peer
        .wait_event("the peer's resource conclusion", "resource_sent", STEP, |event| {
            event["link_id"] == link_hex.as_str()
        })
        .await;
    assert_eq!(received.len(), size);
    assert_eq!(sent["sha256"], sha256_hex(&received).as_str(), "{sent}");

    let mut data = vec![0_u8; size];
    OsRng.fill_bytes(&mut data);
    rust.transport.send_resource(&link_id, data.clone(), None).await.expect("send_resource");
    let concluded = peer
        .wait_event("the peer receiving the Rust resource", "resource_concluded", TRANSFER, |event| {
            event["link_id"] == link_hex.as_str()
        })
        .await;
    assert_eq!(concluded["size"], size, "{concluded}");
    assert_eq!(concluded["sha256"], sha256_hex(&data).as_str(), "{concluded}");

    if mtu.is_some() {
        let adverts = peer.events("advert");
        assert!(adverts.iter().any(|advert| advert["dir"] == "rx"), "{adverts:?}");
        assert!(adverts.iter().any(|advert| advert["dir"] == "tx"), "{adverts:?}");
        assert!(adverts.iter().all(|advert| advert["m_len"] == 0), "{adverts:?}");
    }
}
