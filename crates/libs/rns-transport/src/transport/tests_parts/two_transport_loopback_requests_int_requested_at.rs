// Loopback coverage for a request stamped with an integer `requested_at`, the shape a
// Reticulum-Go requester sends, using the bytes RNS 1.6.2 packs for one. The handler runs
// under the id Python derives from the bytes it received: the request packet's truncated
// hash (`RNS/Link.py:1118`), or `truncated_hash` over the assembled request Resource
// (`RNS/Link.py:1002`). Helpers come from the sibling `tests_parts` files.

/// `umsgpack.packb([1700000000, ph, "int stamped"])` and the id Python gives it as a
/// request Resource.
fn int_stamped_python_request() -> (Vec<u8>, RequestId, rmpv::Value) {
    let vector = &stamp_fixture()["request_interop"];
    let packed = stamp_fixture_hex(&vector["packed"]);
    let id = <[u8; 16]>::try_from(stamp_fixture_hex(&vector["request_id"]).as_slice())
        .expect("16-byte request id");
    let data = rmpv::Value::from(vector["data"].as_str().expect("request data"));
    (packed, RequestId::new(id), data)
}

/// Echoes the request and reports the id and `requested_at` the handler was given.
fn stamp_recording_handler(
    seen: tokio::sync::mpsc::UnboundedSender<(RequestId, f64)>,
) -> impl Fn(InboundRequest) -> std::future::Ready<Option<RequestResponse>> + Send + Sync {
    move |request: InboundRequest| {
        seen.send((request.request_id(), request.requested_at())).expect("test receiver");
        std::future::ready(Some(RequestResponse::Value(request.into_data())))
    }
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn two_transport_loopback_request_int_requested_at_packet_is_answered_under_its_packet_id() {
    let mut pair = loopback_request_pair("request-int-requested-at").await;
    let (seen_tx, mut seen_rx) = tokio::sync::mpsc::unbounded_channel();
    register_handler(&pair, "/echo", RequestAllow::All, stamp_recording_handler(seen_tx)).await;
    let (packed, _, data) = int_stamped_python_request();

    let id = send_packed_request(&pair, &packed).await;

    assert_eq!(await_response(&mut pair, id).await, data);
    assert_eq!(seen_rx.try_recv().expect("the handler ran"), (id, 1700000000.0));

    timeout(STOP_TIMEOUT, pair.handles.listener.transport.stop()).await.expect("listener stops");
    timeout(STOP_TIMEOUT, pair.handles.connector.transport.stop()).await.expect("connector stops");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn two_transport_loopback_request_int_requested_at_resource_is_answered_under_the_python_id() {
    let mut pair = loopback_request_pair("request-int-requested-at-resource").await;
    let (seen_tx, mut seen_rx) = tokio::sync::mpsc::unbounded_channel();
    register_handler(&pair, "/echo", RequestAllow::All, stamp_recording_handler(seen_tx)).await;
    let (packed, python_id, data) = int_stamped_python_request();

    send_packed_request_as_resource(&pair, python_id, packed).await;

    assert_eq!(await_response(&mut pair, python_id).await, data);
    assert_eq!(seen_rx.try_recv().expect("the handler ran"), (python_id, 1700000000.0));

    timeout(STOP_TIMEOUT, pair.handles.listener.transport.stop()).await.expect("listener stops");
    timeout(STOP_TIMEOUT, pair.handles.connector.transport.stop()).await.expect("connector stops");
}
