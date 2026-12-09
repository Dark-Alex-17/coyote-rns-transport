// Stamped link requests leaving the transport: `link` grinds the request's X25519 key at
// the destination's cost before it sends anything, shares one grind per destination,
// and `restart_link` grinds a fresh key so a re-request is not a duplicate packet
// (`RNS/Link.py:319-372`, `RNS/Transport.py:1960-1970`).

use super::link_stamp::LinkGrindTurn;
use crate::stamp::{stamp_valid, LINK_COST_CAP};

const CHEAP_LINK_COST: f64 = 2.0;
const SENT_WITHIN: Duration = Duration::from_secs(10);
const QUIET_WINDOW: Duration = Duration::from_millis(100);

fn cheap_link_policy() -> StampPolicy {
    StampPolicy::python_1_6_2()
        .with_default_link_cost(CHEAP_LINK_COST)
        .expect("a finite link cost")
}

/// A one worker policy whose link grinds give up after `timeout`. The cost 100 legs use
/// [`MIN_STAMP_TIMEOUT`] so they fail fast; the cost 2 legs use [`SENT_WITHIN`] so a slow
/// runner does not fail them.
fn timed_link_policy(timeout: Duration) -> StampPolicy {
    cheap_link_policy().with_link_stamp_timeout(timeout).with_max_workers(1)
}

async fn set_stamp_policy(transport: &Transport, policy: StampPolicy) {
    transport.get_handler().lock().await.config.set_stamp_policy(policy);
}

/// A broadcasting transport on `policy` and the channel its requests go out on.
async fn stamped_link_transport(
    name: &str,
    policy: StampPolicy,
) -> (Transport, crate::iface::InterfaceChannel) {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new(name, &identity, true);
    config.set_stamp_policy(policy);
    let transport = Transport::new(config);
    let channel =
        transport.iface_manager().lock().await.new_channel_with_role(8, IfaceRole::Unicast);
    (transport, channel)
}

/// Gives `destination` an announced link cost, with an output destination so the
/// periodic cleanup keeps it.
async fn remember_link_cost(transport: &Transport, destination: DestinationDesc, cost: f64) {
    let handler = transport.get_handler();
    let mut handler = handler.lock().await;
    handler.record_remote_link_cost(destination.address_hash, Some(cost));
    let output =
        crate::destination::SingleOutputDestination::new(destination.identity, destination.name);
    handler.single_out_destinations.insert(destination.address_hash, Arc::new(Mutex::new(output)));
}

async fn sent_link_request(channel: &mut crate::iface::InterfaceChannel) -> Packet {
    loop {
        let sent = timeout(SENT_WITHIN, channel.tx_channel.recv())
            .await
            .expect("a link request left the interface")
            .expect("tx channel open");
        if sent.packet.header.packet_type == PacketType::LinkRequest {
            return sent.packet;
        }
    }
}

async fn no_link_request(channel: &mut crate::iface::InterfaceChannel) {
    let deadline = tokio::time::Instant::now() + QUIET_WINDOW;
    while let Ok(Some(sent)) = tokio::time::timeout_at(deadline, channel.tx_channel.recv()).await {
        assert_ne!(sent.packet.header.packet_type, PacketType::LinkRequest, "no link request sent");
    }
}

/// Whether the request's X25519 key is a stamp at `cost` over `destination || Ed25519 key`.
fn request_stamp_valid(request: &Packet, cost: f64) -> bool {
    let data = request.data.as_slice();
    let material = [request.destination.as_slice(), &data[32..64]].concat();
    stamp_valid(&data[..32], cost, &material)
}

async fn out_link(transport: &Transport, destination: &AddressHash) -> Option<Arc<Mutex<Link>>> {
    transport.get_handler().lock().await.out_links.get(destination).cloned()
}

#[tokio::test]
async fn restarting_a_stamped_link_sends_a_new_stamped_request_each_time() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-restart", cheap_link_policy()).await;
    let destination = unknown_remote_destination();

    let link = transport.link(destination).await.expect("a stamped link request is sent");
    let mut requests = vec![sent_link_request(&mut channel).await];
    let mut link_ids = vec![*link.lock().await.id()];
    for _ in 0..2 {
        transport.restart_link(&link).await.expect("the link restarts");
        requests.push(sent_link_request(&mut channel).await);
        link_ids.push(*link.lock().await.id());
    }

    assert_eq!(link.lock().await.stamp_cost(), Some(CHEAP_LINK_COST));
    assert_eq!(link.lock().await.status(), LinkStatus::Pending);
    let hashes: std::collections::HashSet<_> = requests.iter().map(Packet::hash).collect();
    assert_eq!(hashes.len(), 3, "every request has its own packet hash");
    let ids: std::collections::HashSet<_> = link_ids.iter().collect();
    assert_eq!(ids.len(), 3, "every request has its own link id");
    for request in &requests {
        assert_eq!(request.destination, destination.address_hash);
        assert!(request_stamp_valid(request, CHEAP_LINK_COST), "every key is a stamp");
        assert_eq!(request.data.as_slice()[32..64], requests[0].data.as_slice()[32..64]);
    }
    assert!(Arc::ptr_eq(&out_link(&transport, &destination.address_hash).await.expect("kept"), &link));
}

#[tokio::test]
async fn a_sync_restart_of_a_stamped_link_keeps_the_ground_key() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-sync-restart", cheap_link_policy()).await;
    let link = transport.link(unknown_remote_destination()).await.expect("a stamped link");
    let first = sent_link_request(&mut channel).await;

    let again = {
        let mut link = link.lock().await;
        link.restart();
        link.request()
    };

    assert_eq!(again.data.as_slice()[..32], first.data.as_slice()[..32], "the ground key is kept");
    assert!(request_stamp_valid(&again, CHEAP_LINK_COST));
    assert_eq!(link.lock().await.stamp_cost(), Some(CHEAP_LINK_COST));
}

#[tokio::test(flavor = "current_thread")]
async fn a_default_cost_grind_runs_off_the_runtime_thread() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-default-cost", StampPolicy::python_1_6_2()).await;
    let destination = unknown_remote_destination();
    let ticks = Arc::new(AtomicUsize::new(0));
    let ticker = tokio::spawn({
        let ticks = ticks.clone();
        async move {
            loop {
                ticks.fetch_add(1, Ordering::Relaxed);
                tokio::task::yield_now().await;
            }
        }
    });

    let link = transport.link(destination).await.expect("a stamped link request is sent");
    let ticks_during_link = ticks.load(Ordering::Relaxed);
    ticker.abort();

    assert!(ticks_during_link > 0, "the single runtime thread ran other tasks during the grind");
    let cost = StampPolicy::python_1_6_2().default_link_cost();
    assert_eq!(link.lock().await.stamp_cost(), Some(cost));
    assert!(request_stamp_valid(&sent_link_request(&mut channel).await, cost));
}

#[tokio::test]
async fn a_link_grind_past_its_timeout_sends_nothing_and_frees_the_destination() {
    let policy = timed_link_policy(MIN_STAMP_TIMEOUT);
    let (transport, mut channel) = stamped_link_transport("stamped-timeout", policy).await;
    let destination = unknown_remote_destination();
    remember_link_cost(&transport, destination, 100.0).await;

    let result = transport.link(destination).await;

    assert!(matches!(result, Err(RnsError::StampUnavailable)), "{:?}", result.err());
    no_link_request(&mut channel).await;
    assert!(out_link(&transport, &destination.address_hash).await.is_none(), "no link is kept");

    set_stamp_policy(&transport, timed_link_policy(SENT_WITHIN)).await;
    remember_link_cost(&transport, destination, CHEAP_LINK_COST).await;
    let link = transport.link(destination).await.expect("a later link grinds anew");
    assert_eq!(link.lock().await.stamp_cost(), Some(CHEAP_LINK_COST));
    assert!(request_stamp_valid(&sent_link_request(&mut channel).await, CHEAP_LINK_COST));
}

#[tokio::test]
async fn concurrent_links_during_a_grind_share_one_link_and_one_request() {
    let policy = StampPolicy::python_1_6_2()
        .with_default_link_cost(8.0)
        .expect("a finite link cost")
        .with_max_workers(1);
    let (transport, mut channel) = stamped_link_transport("stamped-concurrent", policy).await;
    let destination = unknown_remote_destination();

    let (first, second) = tokio::join!(transport.link(destination), transport.link(destination));

    let (first, second) = (first.expect("first link"), second.expect("second link"));
    assert!(Arc::ptr_eq(&first, &second), "both calls return the same link");
    assert!(request_stamp_valid(&sent_link_request(&mut channel).await, 8.0));
    no_link_request(&mut channel).await;
}

#[tokio::test]
async fn an_announced_link_cost_of_zero_sends_a_plain_request() {
    let (transport, mut channel) = stamped_link_transport("stamped-zero", cheap_link_policy()).await;
    let destination = unknown_remote_destination();
    remember_link_cost(&transport, destination, 0.0).await;

    let link = transport.link(destination).await.expect("a plain link request is sent");

    assert_eq!(link.lock().await.stamp_cost(), None);
    assert_eq!(sent_link_request(&mut channel).await.destination, destination.address_hash);
}

#[tokio::test]
async fn a_dropped_link_call_mid_grind_lets_a_waiting_call_grind_instead() {
    let policy = cheap_link_policy().with_max_workers(1);
    let (transport, mut channel) = stamped_link_transport("stamped-dropped", policy).await;
    let destination = unknown_remote_destination();
    remember_link_cost(&transport, destination, f64::from(LINK_COST_CAP)).await;
    let mut abandoned = Box::pin(transport.link(destination));
    assert!(timeout(QUIET_WINDOW, &mut abandoned).await.is_err(), "a cost 40 grind is still running");

    remember_link_cost(&transport, destination, CHEAP_LINK_COST).await;
    let waiting = transport.link(destination);
    tokio::pin!(waiting);
    assert!(timeout(QUIET_WINDOW, &mut waiting).await.is_err(), "the second call waits");
    drop(abandoned);

    let link = timeout(SENT_WITHIN, waiting).await.expect("the waiting call returns").expect("link");
    assert_eq!(link.lock().await.stamp_cost(), Some(CHEAP_LINK_COST));
    assert!(request_stamp_valid(&sent_link_request(&mut channel).await, CHEAP_LINK_COST));
}

#[tokio::test]
async fn a_link_activated_while_its_restart_waits_is_left_active() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-activated", cheap_link_policy()).await;
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "delivery"),
    };
    let link = transport.link(destination).await.expect("a stamped link");
    let request = sent_link_request(&mut channel).await;
    let (events, _) = tokio::sync::broadcast::channel(4);
    let mut responder =
        Link::new_from_request(&request, signer.sign_key().clone(), destination, events)
            .expect("the request parses");

    let LinkGrindTurn::Owner(held) =
        transport.link_grinds.claim_or_wait(destination.address_hash, &transport.cancel).await
    else {
        panic!("nothing grinds for the destination");
    };
    let restart = transport.restart_link(&link);
    tokio::pin!(restart);
    assert!(timeout(QUIET_WINDOW, &mut restart).await.is_err(), "the restart waits on the grind");
    let iface = AddressHash::new_from_rand(OsRng);
    assert!(matches!(
        link.lock().await.handle_packet(&responder.prove(), iface),
        crate::destination::link::LinkHandleResult::Activated
    ));
    drop(held);

    timeout(SENT_WITHIN, restart).await.expect("the restart returns").expect("restart");
    assert_eq!(link.lock().await.status(), LinkStatus::Active, "the active link is left as it is");
    assert_eq!(*link.lock().await.id(), LinkId::from(&request));
    no_link_request(&mut channel).await;
}

#[tokio::test]
async fn restarting_an_accepted_link_is_refused() {
    let (transport, _channel) = stamped_link_transport("stamped-inbound", cheap_link_policy()).await;
    let signer = PrivateIdentity::new_from_rand(OsRng);
    let identity = *signer.as_identity();
    let destination = DestinationDesc {
        identity,
        address_hash: identity.address_hash,
        name: DestinationName::new("lxmf", "delivery"),
    };
    let (events, _) = tokio::sync::broadcast::channel(4);
    let request = Link::new(destination, events.clone()).request();
    let accepted = Link::new_from_request(&request, signer.sign_key().clone(), destination, events)
        .expect("the request parses");

    let result = transport.restart_link(&Arc::new(Mutex::new(accepted))).await;

    assert!(matches!(result, Err(RnsError::InvalidArgument)), "{result:?}");
}

#[tokio::test]
async fn restarting_after_the_destination_announces_cost_zero_sends_a_plain_key() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-restart-zero", cheap_link_policy()).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    let stamped = sent_link_request(&mut channel).await;
    remember_link_cost(&transport, destination, 0.0).await;

    transport.restart_link(&link).await.expect("the link restarts");

    let plain = sent_link_request(&mut channel).await;
    assert_ne!(plain.data.as_slice()[..32], stamped.data.as_slice()[..32], "a new key is sent");
    assert_eq!(link.lock().await.stamp_cost(), None);
    assert!(!link.lock().await.has_fresh_secret_for_test(), "no stamped key is kept for later");
}

#[tokio::test]
async fn a_restart_grind_past_its_timeout_leaves_the_link_and_sends_nothing() {
    let policy = timed_link_policy(SENT_WITHIN);
    let (transport, mut channel) = stamped_link_transport("stamped-restart-timeout", policy).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    let request = sent_link_request(&mut channel).await;
    set_stamp_policy(&transport, timed_link_policy(MIN_STAMP_TIMEOUT)).await;
    remember_link_cost(&transport, destination, 100.0).await;

    let result = transport.restart_link(&link).await;

    assert!(matches!(result, Err(RnsError::StampUnavailable)), "{result:?}");
    no_link_request(&mut channel).await;
    assert_eq!(*link.lock().await.id(), LinkId::from(&request), "the link id is kept");
    let again = link.lock().await.request();
    assert_eq!(again.data.as_slice()[..32], request.data.as_slice()[..32], "the key is kept");
    assert_eq!(link.lock().await.stamp_cost(), Some(CHEAP_LINK_COST));
}

#[tokio::test]
async fn restarting_a_link_without_a_path_or_broadcast_is_refused() {
    let identity = PrivateIdentity::new_from_rand(OsRng);
    let mut config = TransportConfig::new("stamped-restart-no-path", &identity, false);
    config.set_stamp_policy(cheap_link_policy());
    let transport = Transport::new(config);
    let mut channel =
        transport.iface_manager().lock().await.new_channel_with_role(8, IfaceRole::Unicast);
    let (events, _) = tokio::sync::broadcast::channel(4);
    let link = Arc::new(Mutex::new(Link::new(unknown_remote_destination(), events)));

    let result = transport.restart_link(&link).await;

    assert!(matches!(result, Err(RnsError::NoPath)), "{result:?}");
    no_link_request(&mut channel).await;
}

#[tokio::test]
async fn a_restart_leaves_a_link_that_replaced_it_in_place() {
    let (transport, mut channel) =
        stamped_link_transport("stamped-superseded", cheap_link_policy()).await;
    let destination = unknown_remote_destination();
    let link = transport.link(destination).await.expect("a stamped link");
    let request = sent_link_request(&mut channel).await;
    let LinkGrindTurn::Owner(held) =
        transport.link_grinds.claim_or_wait(destination.address_hash, &transport.cancel).await
    else {
        panic!("nothing grinds for the destination");
    };
    let restart = transport.restart_link(&link);
    tokio::pin!(restart);
    assert!(timeout(QUIET_WINDOW, &mut restart).await.is_err(), "the restart waits on the grind");
    let (events, _) = tokio::sync::broadcast::channel(4);
    let newer = Arc::new(Mutex::new(Link::new(destination, events)));
    transport.get_handler().lock().await.out_links.insert(destination.address_hash, newer.clone());
    drop(held);

    timeout(SENT_WITHIN, restart).await.expect("the restart returns").expect("restart");
    let kept = out_link(&transport, &destination.address_hash).await.expect("a link is kept");
    assert!(Arc::ptr_eq(&kept, &newer), "the newer link is kept");
    assert_eq!(*link.lock().await.id(), LinkId::from(&request), "the replaced link is not restarted");
    no_link_request(&mut channel).await;
}

#[test]
fn a_link_cost_that_is_not_finite_or_above_zero_is_no_stamp_cost() {
    let (events, _) = tokio::sync::broadcast::channel(4);
    let link_at = |cost| {
        Link::new_with_identity(
            unknown_remote_destination(),
            events.clone(),
            PrivateIdentity::new_from_rand(OsRng),
            Some(cost),
        )
    };
    for cost in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
        assert_eq!(link_at(cost).stamp_cost(), None, "cost {cost}");
    }
    assert_eq!(link_at(CHEAP_LINK_COST).stamp_cost(), Some(CHEAP_LINK_COST));
}
