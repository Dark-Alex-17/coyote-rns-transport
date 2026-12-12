// Loopback coverage for `InboundRequest::data_bytes` and `into_parts_with_bytes`: the
// handler sees the msgpack bytes of `unpacked_request[2]` (`RNS/Link.py:808`) exactly as
// the requester sent them, for a request packet and for a request Resource. The body is a
// `bin32` header on a 3-byte payload, an encoding no msgpack writer would pick, so a
// re-encoded value cannot pass for the bytes received. Helpers come from the sibling
// `tests_parts` files.

/// `bin32` (0xc6) with a 4-byte length of 3, then `abc`.
const NON_MINIMAL_BIN: [u8; 8] = [0xc6, 0x00, 0x00, 0x00, 0x03, b'a', b'b', b'c'];

/// `[1.5, PathHash::of(path), <NON_MINIMAL_BIN>]` packed by hand.
fn request_with_non_minimal_body(path: &str) -> Vec<u8> {
    let mut packed = vec![0x93, 0xcb];
    packed.extend_from_slice(&1.5f64.to_be_bytes());
    packed.extend_from_slice(&[0xc4, 0x10]);
    packed.extend_from_slice(&PathHash::of(path).to_bytes());
    packed.extend_from_slice(&NON_MINIMAL_BIN);
    packed
}

/// What the handler saw: `data()`, `data_bytes()`, then the value and bytes
/// `into_parts_with_bytes` gave it.
type SeenBody = (rmpv::Value, Vec<u8>, rmpv::Value, Vec<u8>);

/// Echoes the request and reports what the borrowed and owned accessors returned.
fn data_bytes_recording_handler(
    seen: tokio::sync::mpsc::UnboundedSender<SeenBody>,
) -> impl Fn(InboundRequest) -> std::future::Ready<Option<RequestResponse>> + Send + Sync {
    move |request: InboundRequest| {
        let borrowed = (request.data().clone(), request.data_bytes().to_vec());
        let (data, data_bytes, _tracker) = request.into_parts_with_bytes();
        seen.send((borrowed.0, borrowed.1, data.clone(), data_bytes)).expect("test receiver");
        std::future::ready(Some(RequestResponse::Value(data)))
    }
}

fn assert_body_kept_as_sent(seen: SeenBody) {
    let (data, data_bytes, owned_data, owned_bytes) = seen;
    let abc = rmpv::Value::Binary(b"abc".to_vec());
    assert_eq!(data, abc);
    assert_eq!(owned_data, abc);
    assert_eq!(data_bytes, NON_MINIMAL_BIN);
    assert_eq!(owned_bytes, NON_MINIMAL_BIN);

    let mut rmpv_encoded = Vec::new();
    rmpv::encode::write_value(&mut rmpv_encoded, &data).expect("encodes into a Vec");
    let mut rmp_encoded = Vec::new();
    rmp::encode::write_bin(&mut rmp_encoded, b"abc").expect("encodes into a Vec");
    assert_eq!(rmpv_encoded, [0xc4, 0x03, b'a', b'b', b'c']);
    assert_ne!(data_bytes, rmpv_encoded, "data_bytes is not a re-encoding");
    assert_ne!(data_bytes, rmp_encoded, "data_bytes is not a re-encoding");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn two_transport_loopback_request_packet_data_bytes_are_the_bytes_sent() {
    let mut pair = loopback_request_pair("request-data-bytes-packet").await;
    let (seen_tx, mut seen_rx) = tokio::sync::mpsc::unbounded_channel();
    register_handler(&pair, "/echo", RequestAllow::All, data_bytes_recording_handler(seen_tx))
        .await;

    let id = send_packed_request(&pair, &request_with_non_minimal_body("/echo")).await;

    assert_eq!(await_response(&mut pair, id).await, rmpv::Value::Binary(b"abc".to_vec()));
    assert_body_kept_as_sent(seen_rx.try_recv().expect("the handler ran"));

    timeout(STOP_TIMEOUT, pair.handles.listener.transport.stop()).await.expect("listener stops");
    timeout(STOP_TIMEOUT, pair.handles.connector.transport.stop()).await.expect("connector stops");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn two_transport_loopback_request_resource_data_bytes_are_the_bytes_sent() {
    let mut pair = loopback_request_pair("request-data-bytes-resource").await;
    let (seen_tx, mut seen_rx) = tokio::sync::mpsc::unbounded_channel();
    register_handler(&pair, "/echo", RequestAllow::All, data_bytes_recording_handler(seen_tx))
        .await;
    let packed = request_with_non_minimal_body("/echo");
    let id = RequestId::of_packed_request(&packed);

    send_packed_request_as_resource(&pair, id, packed).await;

    assert_eq!(await_response(&mut pair, id).await, rmpv::Value::Binary(b"abc".to_vec()));
    assert_body_kept_as_sent(seen_rx.try_recv().expect("the handler ran"));

    timeout(STOP_TIMEOUT, pair.handles.listener.transport.stop()).await.expect("listener stops");
    timeout(STOP_TIMEOUT, pair.handles.connector.transport.stop()).await.expect("connector stops");
}
