// Stamped path requests leaving the transport: the expired-path re-request and the public
// `request_path` are both queued for the stamped path request worker, which grinds and
// sends them, and sends nothing when the grind runs out of time; the public call returns
// at once and sends unstamped when the policy does not emit (`RNS/Transport.py:3919-3945`,
// `:4234-4265`).

use crate::stamp::{
    PathRequestStampExt, MIN_STAMP_TIMEOUT, PATH_REQUEST_LENGTH, PATH_REQUEST_STAMPED_LENGTH,
};

/// The tag and stamp block of a stamped path request for `destination` sent by
/// `identity`, after checking its body layout.
fn stamped_request_parts(
    data: &[u8],
    destination: &AddressHash,
    identity: &AddressHash,
) -> (Vec<u8>, PathRequestStampExt) {
    assert_eq!(data.len(), PATH_REQUEST_STAMPED_LENGTH);
    assert_eq!(&data[..16], destination.as_slice());
    assert_eq!(&data[16..32], identity.as_slice(), "the body carries the sender's identity hash");
    let (_, ext) = PathRequestStampExt::split_request(data).expect("a stamped request splits");
    (data[32..48].to_vec(), ext.expect("a stamp block"))
}

fn path_request_transport(name: &str, policy: StampPolicy) -> (Transport, PrivateIdentity) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new(name, &identity, true);
    config.set_stamp_policy(policy);
    (Transport::new(config), identity)
}

fn low_pr_value_policy() -> StampPolicy {
    StampPolicy::python_1_6_2().with_pr_value(1.0).expect("a valid path request value")
}

async fn sent_request(channel: &mut crate::iface::InterfaceTxReceiver) -> TxMessage {
    timeout(Duration::from_secs(10), channel.recv())
        .await
        .expect("the request left the interface")
        .expect("tx channel open")
}

/// The trace of a public request queued for the worker: it matched one interface and
/// nothing was sent inline.
const QUEUED_ON_ONE_IFACE: crate::iface::TxDispatchTrace =
    crate::iface::TxDispatchTrace { matched_ifaces: 1, sent_ifaces: 0, queued_ifaces: 0, failed_ifaces: 0 };

async fn cooldown_recorded(transport: &Transport, destination: &AddressHash) -> bool {
    transport.get_handler().lock().await.path_requests.outgoing_request_recently_sent(
        destination,
        tokio::time::Instant::now(),
        Duration::from_secs(60),
    )
}

#[tokio::test]
async fn expired_path_re_request_is_sent_stamped_from_the_drain_worker() {
    let local_identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new("stamped-rediscovery", &local_identity, true);
    config.set_retransmit(true);
    config.set_link_proof_timeout_secs(0);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    let transport = Transport::new(config);
    let handler = transport.get_handler();
    let (mut blocked_channel, mut alternate_channel) = {
        let iface_manager = transport.iface_manager();
        let mut ifaces = iface_manager.lock().await;
        (
            ifaces.new_channel_with_role_and_mode(
                16,
                crate::iface::IfaceRole::Unicast,
                crate::iface::InterfaceMode::Full,
            ),
            ifaces.new_channel_with_role_and_mode(
                16,
                crate::iface::IfaceRole::Unicast,
                crate::iface::InterfaceMode::Full,
            ),
        )
    };
    let blocked_iface = *blocked_channel.address();
    let destination = SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("lxmf", "delivery"),
    );
    let destination_hash = destination.desc.address_hash;
    let next_hop = AddressHash::new_from_rand(OsRng);
    assert!(handler.lock().await.path_table.restore_tunnel_path(
        destination_hash,
        next_hop,
        1,
        blocked_iface,
        Hash::new_from_slice(b"packet"),
        std::time::Instant::now(),
    ));

    let (link_events, _) = tokio::sync::broadcast::channel(4);
    let mut request = Link::new(destination.desc, link_events).request();
    request.header.hops = 2;
    handle_link_request_as_intermediate(
        blocked_iface,
        next_hop,
        blocked_iface,
        &request,
        handler.lock().await,
    )
    .await;
    timeout(Duration::from_millis(200), blocked_channel.tx_channel.recv())
        .await
        .expect("link request should forward to the current next-hop iface")
        .expect("tx channel open");

    tokio::time::sleep(Duration::from_millis(1)).await;
    super::jobs::handle_link_table_cleanup(handler.lock().await).await;

    let rediscovery = timeout(Duration::from_secs(10), alternate_channel.tx_channel.recv())
        .await
        .expect("the drain worker sends the stamped re-request")
        .expect("tx channel open");
    assert_eq!(rediscovery.tx_type, crate::iface::TxMessageType::Broadcast(Some(blocked_iface)));
    let (tag, ext) = stamped_request_parts(
        rediscovery.packet.data.as_slice(),
        &destination_hash,
        local_identity.address_hash(),
    );
    assert!(ext.validate(destination_hash.as_slice(), &tag, 15.8));
    assert!(blocked_channel.tx_channel.try_recv().is_err());
}

#[tokio::test]
async fn public_request_path_with_emit_on_queues_a_stamped_request_with_the_caller_tag() {
    let (transport, identity) = path_request_transport("stamped-request", low_pr_value_policy());
    let mut channel = transport.iface_manager().lock().await.new_channel(8);
    let iface = *channel.address();
    let destination = AddressHash::new_from_rand(OsRng);
    let caller_tag = vec![0x5c; 16];

    let dispatch = transport.request_path(&destination, Some(iface), Some(caller_tag.clone())).await;

    assert_eq!(dispatch, QUEUED_ON_ONE_IFACE, "the worker sends it later");
    let sent = sent_request(&mut channel.tx_channel).await;
    let (tag, ext) =
        stamped_request_parts(sent.packet.data.as_slice(), &destination, identity.address_hash());
    assert_eq!(tag, caller_tag);
    assert!(ext.validate(destination.as_slice(), &tag, 1.0));
}

#[tokio::test]
async fn a_queued_public_request_on_an_unknown_interface_matches_none() {
    let (transport, _identity) = path_request_transport("stamped-unknown-iface", low_pr_value_policy());
    let _channel = transport.iface_manager().lock().await.new_channel(8);
    let unknown_iface = AddressHash::new_from_rand(OsRng);
    let destination = AddressHash::new_from_rand(OsRng);

    let dispatch = transport.request_path(&destination, Some(unknown_iface), None).await;

    assert_eq!(dispatch, crate::iface::TxDispatchTrace::default());
    assert!(!cooldown_recorded(&transport, &destination).await, "nothing was queued");
    assert!(transport.get_handler().lock().await.pending_stamped_path_requests.take_all().is_empty());
}

#[tokio::test]
async fn a_scoped_public_request_is_queued_beside_an_unscoped_one() {
    let (transport, identity) = path_request_transport("stamped-scoped", low_pr_value_policy());
    let mut channel = transport.iface_manager().lock().await.new_channel_with_role_and_mode(
        8,
        crate::iface::IfaceRole::Unicast,
        crate::iface::InterfaceMode::Full,
    );
    let iface = *channel.address();
    let destination = AddressHash::new_from_rand(OsRng);
    assert!(transport.get_handler().lock().await.pending_stamped_path_requests.push(
        destination,
        PathRequestRoute::AllExcept(None),
        None,
        "stamped-scoped",
    ));

    let dispatch = transport.request_path(&destination, Some(iface), None).await;

    assert_eq!(dispatch, QUEUED_ON_ONE_IFACE);
    assert!(cooldown_recorded(&transport, &destination).await, "the scoped request was accepted");
    for _ in 0..2 {
        let sent = sent_request(&mut channel.tx_channel).await;
        stamped_request_parts(sent.packet.data.as_slice(), &destination, identity.address_hash());
    }
}

#[tokio::test]
async fn a_queued_public_request_starts_its_cooldown_and_is_sent_once() {
    let (transport, _identity) = path_request_transport("stamped-cooldown", low_pr_value_policy());
    let mut channel = transport.iface_manager().lock().await.new_channel(8);
    let iface = *channel.address();
    let destination = AddressHash::new_from_rand(OsRng);

    transport.request_path(&destination, Some(iface), None).await;
    assert!(cooldown_recorded(&transport, &destination).await, "recorded at queue time");
    // Nothing yields to the worker on this single-threaded runtime before the second call,
    // so the first entry is still queued and the second is the duplicate push drops.
    transport.request_path(&destination, Some(iface), None).await;

    sent_request(&mut channel.tx_channel).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(channel.tx_channel.try_recv().is_err(), "the duplicate is not sent");
}

#[tokio::test]
async fn a_public_request_the_full_queue_drops_leaves_the_cooldown_alone() {
    let (transport, _identity) = path_request_transport("stamped-queue-full", low_pr_value_policy());
    {
        let handler = transport.get_handler();
        let handler = handler.lock().await;
        for byte in 0..super::path_requests::STAMPED_PATH_REQUEST_QUEUE_CAP as u8 {
            assert!(handler.pending_stamped_path_requests.push(
                AddressHash::new([byte; ADDRESS_HASH_SIZE]),
                PathRequestRoute::OnIface(None),
                None,
                "stamped-queue-full",
            ));
        }
    }
    let destination = AddressHash::new_from_rand(OsRng);

    transport.request_path(&destination, None, None).await;

    assert!(!cooldown_recorded(&transport, &destination).await);
}

#[tokio::test]
async fn public_request_path_with_emit_off_sends_an_unstamped_request() {
    let policy = StampPolicy::python_1_6_2().with_emit(false);
    let (transport, _identity) = path_request_transport("unstamped-request", policy);
    let mut channel = transport.iface_manager().lock().await.new_channel(8);
    let iface = *channel.address();
    let destination = AddressHash::new_from_rand(OsRng);

    let dispatch = transport.request_path(&destination, Some(iface), None).await;

    assert_eq!(dispatch.sent_ifaces, 1);
    let sent = sent_request(&mut channel.tx_channel).await;
    assert_eq!(sent.packet.data.len(), PATH_REQUEST_LENGTH);
}

#[tokio::test]
async fn public_request_path_whose_stamp_times_out_sends_nothing() {
    let policy = StampPolicy::python_1_6_2()
        .with_pr_value(f64::from(crate::stamp::STAMP_COST_CAP))
        .expect("a valid path request value")
        .with_pr_stamp_timeout(MIN_STAMP_TIMEOUT);
    let (transport, _identity) = path_request_transport("stamp-timeout", policy);
    let mut channel = transport.iface_manager().lock().await.new_channel(8);
    let iface = *channel.address();
    let destination = AddressHash::new_from_rand(OsRng);

    let dispatch = transport.request_path(&destination, Some(iface), None).await;

    assert_eq!(dispatch, QUEUED_ON_ONE_IFACE);
    tokio::time::sleep(MIN_STAMP_TIMEOUT + Duration::from_millis(300)).await;
    assert!(channel.tx_channel.try_recv().is_err(), "nothing is sent without a stamp");
}

#[tokio::test]
async fn public_request_path_with_an_unbounded_stamp_timeout_is_sent() {
    let policy = low_pr_value_policy().with_pr_stamp_timeout(Duration::MAX);
    let (transport, _identity) = path_request_transport("stamp-timeout-max", policy);
    let mut channel = transport.iface_manager().lock().await.new_channel(8);
    let iface = *channel.address();
    let destination = AddressHash::new_from_rand(OsRng);

    transport.request_path(&destination, Some(iface), None).await;

    let sent = sent_request(&mut channel.tx_channel).await;
    assert_eq!(sent.packet.data.len(), PATH_REQUEST_STAMPED_LENGTH);
}

#[tokio::test]
async fn await_path_keeps_its_deadline_while_the_stamp_grinds() {
    let policy = StampPolicy::python_1_6_2()
        .with_pr_value(f64::from(crate::stamp::STAMP_COST_CAP))
        .expect("a valid path request value")
        .with_pr_stamp_timeout(Duration::from_secs(1));
    let (transport, _identity) = path_request_transport("stamped-await-path", policy);
    let _channel = transport.iface_manager().lock().await.new_channel(8);
    let destination = AddressHash::new_from_rand(OsRng);

    let started = std::time::Instant::now();
    let found = transport.await_path(&destination, Duration::from_millis(100), None).await;

    assert!(!found);
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(500), "await_path took {elapsed:?}");
}
