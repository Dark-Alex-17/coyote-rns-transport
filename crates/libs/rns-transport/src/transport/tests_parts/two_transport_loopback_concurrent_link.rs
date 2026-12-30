// Concurrent `Transport::link` calls to one destination between two Rust transports over
// loopback TCP. Helpers come from the sibling `tests_parts` files.

const CONCURRENT_LINK_CALLS: usize = 6;
/// Well inside the establishment timeout a displaced link would wait out.
const CONCURRENT_LINK_ACTIVATION: Duration = Duration::from_secs(5);
/// How long the listener is watched for a second link request after the shared link
/// activates; a duplicate request still in flight would be registered within it.
const CONCURRENT_LINK_DUPLICATE_WINDOW: Duration = Duration::from_millis(500);

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[deny(clippy::await_holding_invalid_type)]
async fn concurrent_link_calls_to_one_destination_share_one_link_that_activates() {
    let listener = listener("concurrent-link-listener", TcpClient::DEFAULT_MTU).await;
    let mut connector =
        connector("concurrent-link-connector", listener.port, TcpClient::DEFAULT_MTU).await;
    listener.await_accepted_connections(1).await;
    let (_destination, desc) =
        register_in_destination(&listener.transport, "loopback", "concurrent").await;
    let learned = learn_announce(&mut connector.announces, &desc.address_hash).await;
    let mut out_events = connector.transport.out_link_events();

    let initiator = Arc::new(connector.transport);
    let start = Arc::new(tokio::sync::Barrier::new(CONCURRENT_LINK_CALLS));
    let calls: Vec<_> = (0..CONCURRENT_LINK_CALLS)
        .map(|_| {
            let transport = initiator.clone();
            let start = start.clone();
            tokio::spawn(async move {
                start.wait().await;
                transport.link(learned).await
            })
        })
        .collect();
    let mut links = Vec::with_capacity(CONCURRENT_LINK_CALLS);
    for call in calls {
        links.push(call.await.expect("link task joins").expect("link request sent"));
    }

    let first = links[0].clone();
    for link in &links[1..] {
        assert!(Arc::ptr_eq(&first, link), "every concurrent link() call returns the same link");
    }
    let link_id = *first.lock().await.id();
    timeout(CONCURRENT_LINK_ACTIVATION, async {
        while first.lock().await.status() != LinkStatus::Active {
            match out_events.recv().await {
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => panic!("link event channel closed"),
            }
        }
    })
    .await
    .expect("the shared link activates well inside the establishment timeout");

    tokio::time::sleep(CONCURRENT_LINK_DUPLICATE_WINDOW).await;
    let handler = listener.transport.get_handler();
    let handler = handler.lock().await;
    assert_eq!(handler.in_links.len(), 1, "one link request reached the listener");
    assert!(handler.in_links.contains_key(&link_id), "the listener registered link {link_id}");
}
