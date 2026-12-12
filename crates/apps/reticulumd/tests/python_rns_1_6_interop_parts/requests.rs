const REQUEST_PATH: &str = "/interop/data-bytes";

/// The peer dials Rust and sends a 3-byte body as a request packet and a body
/// over its link MDU as a request Resource (RNS/Link.py:598-622). The Rust
/// handler reads each body's msgpack bytes with `InboundRequest::data_bytes`;
/// they hash to the `umsgpack.packb(data)` the peer reports for the same
/// request id, and the peer receives a response to each.
async fn run_request_data_bytes_both_forms(topology: Topology) {
    let rnsd = Rnsd16::spawn("requests", topology).await;
    let rust = RustNode::new("rns16-requests").await;
    let (seen_tx, mut seen_rx) = tokio::sync::mpsc::unbounded_channel();
    let handler = move |request: InboundRequest| {
        seen_tx
            .send((request.request_id().to_string(), request.data_bytes().to_vec()))
            .expect("the test holds the receiver");
        std::future::ready(Some(RequestResponse::Value(rmpv::Value::from("ok"))))
    };
    rust.destination
        .lock()
        .await
        .register_request_handler(REQUEST_PATH, Arc::new(handler), RequestAllow::All, false)
        .expect("the handler registers");
    let peer = Peer::spawn(
        &rnsd,
        &rust,
        PeerOptions { dial: true, request_path: REQUEST_PATH, ..Default::default() },
    )
    .await;
    rnsd.wait_for_path(peer.hash).await;
    rust.attach(&rnsd, topology, None).await;
    rust.announce_until_heard(&peer, &[]).await;

    let sent = peer.wait_events("the peer's two requests", "request_sent", 2, STEP, |_| true).await;
    let forms: Vec<&str> = sent.iter().map(|event| event["form"].as_str().unwrap_or("")).collect();
    assert_eq!(forms, ["packet", "resource"], "{sent:?}");
    assert_eq!(sent[0]["data_head_hex"], "c403616263", "umsgpack packs b\"abc\" as bin8");

    let mut seen = Vec::new();
    for _ in 0..sent.len() {
        let next = tokio::time::timeout(TRANSFER, seen_rx.recv()).await;
        seen.push(next.expect("the handler runs").expect("the handler is registered"));
    }
    for event in &sent {
        let id = event["request_id"].as_str().expect("request_sent request_id");
        let (_, bytes) = seen
            .iter()
            .find(|(seen_id, _)| seen_id == id)
            .unwrap_or_else(|| {
                let ids: Vec<&String> = seen.iter().map(|(seen_id, _)| seen_id).collect();
                panic!("the handler never saw request {id}, only {ids:?}")
            });
        assert_eq!(event["data_len"], bytes.len(), "{event}");
        assert_eq!(event["data_sha256"], sha256_hex(bytes).as_str(), "{event}");
        assert_eq!(event["data_head_hex"], hex::encode(&bytes[..8.min(bytes.len())]), "{event}");
    }
    peer.wait_events("both responses at the peer", "response_received", 2, TRANSFER, |_| true)
        .await;
}
