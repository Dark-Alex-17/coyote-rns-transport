// The transport's own announces under its StampPolicy: registration and announce calls turn
// stamping on, one grind per destination runs off the reactor, announces wait for it, and
// the same-second throttle of `RNS/Destination.py:299-311` applies. Grinds go through an
// injected grind function returning the Python 1.6.2 fixture stamp, so no test here burns
// CPU on a real one.

use super::announce_emit::{timebase_gate, AnnounceGrind, TimebaseGate};
use crate::stamp::GrindOutcome;

const EMIT_WAIT: Duration = Duration::from_secs(10);
/// How often a throttle test retries a call sequence that a stalled host spread over two
/// seconds.
const SAME_SECOND_ATTEMPTS: usize = 5;

fn emit_fixture_destination() -> SingleInputDestination {
    let announce = stamp_fixture()["announce"].clone();
    let identity = PrivateIdentity::from_private_key_bytes(&stamp_fixture_hex(
        &announce["identity_private_key"],
    ))
    .expect("fixture identity");
    SingleInputDestination::new(
        identity,
        DestinationName::new(
            announce["app_name"].as_str().expect("app_name"),
            announce["aspects"][0].as_str().expect("aspect"),
        ),
    )
}

fn emit_fixture_stamp() -> [u8; 14] {
    stamp_fixture_hex(&stamp_fixture()["announce"]["stamp"]).try_into().expect("14-byte stamp")
}

/// A grind that holds until the test releases it or the transport cancels it, then
/// returns the fixture stamp.
#[derive(Clone, Default)]
struct GatedGrind {
    calls: Arc<AtomicUsize>,
    release: Arc<std::sync::atomic::AtomicBool>,
    saw_cancel: Arc<std::sync::atomic::AtomicBool>,
}

impl GatedGrind {
    fn grind(&self) -> AnnounceGrind {
        let gate = self.clone();
        let stamp = emit_fixture_stamp();
        Arc::new(move |_material, _value, options| {
            gate.calls.fetch_add(1, Ordering::SeqCst);
            loop {
                if options.cancel().is_cancelled() {
                    gate.saw_cancel.store(true, Ordering::SeqCst);
                    return Ok(GrindOutcome::Cancelled);
                }
                if gate.release.load(Ordering::SeqCst) {
                    return Ok(GrindOutcome::Found((stamp.to_vec(), 25.59)));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        })
    }

    fn release(&self) {
        self.release.store(true, Ordering::SeqCst);
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

fn emitting_transport(name: &str, policy: StampPolicy, grind: AnnounceGrind) -> Transport {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(policy);
    Transport::with_announce_grind(config, grind)
}

/// An interface recording what the transport sends, with announce pacing out of the way.
async fn capture_iface(transport: &Transport) -> crate::iface::InterfaceChannel {
    let manager = transport.iface_manager();
    let mut manager = manager.lock().await;
    let channel = manager.new_channel(16);
    assert!(manager.set_announce_pacing(*channel.address(), 1_000_000_000, 100));
    channel
}

async fn next_announce(
    channel: &mut crate::iface::InterfaceChannel,
    within: Duration,
) -> Option<Packet> {
    next_announce_where(channel, within, |_| true).await
}

/// The next announce of `address`, skipping those of destinations an earlier attempt left.
async fn next_announce_of(
    channel: &mut crate::iface::InterfaceChannel,
    address: AddressHash,
    within: Duration,
) -> Option<Packet> {
    next_announce_where(channel, within, |packet| packet.destination == address).await
}

async fn next_announce_where(
    channel: &mut crate::iface::InterfaceChannel,
    within: Duration,
    wanted: impl Fn(&Packet) -> bool,
) -> Option<Packet> {
    timeout(within, async {
        while let Some(message) = channel.tx_channel.recv().await {
            if message.packet.header.packet_type == PacketType::Announce && wanted(&message.packet)
            {
                return Some(message.packet);
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
}

fn emitted_second(packet: &Packet) -> u64 {
    let announce = DestinationAnnounce::validate(packet).expect("valid announce");
    super::path_table::random_blob_timebase(&announce.random_blob)
}

fn stamp_value_of(packet: &Packet) -> Option<f64> {
    DestinationAnnounce::validate(packet).expect("valid announce").stamp_value
}

async fn wait_for_stamp(destination: &Arc<Mutex<SingleInputDestination>>) {
    timeout(EMIT_WAIT, async {
        while destination.lock().await.stamp().is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the stamp is set");
}

/// Sleeps into the next whole second, so calls made right after share one second unless
/// the host stalls for most of it.
async fn start_of_next_second() {
    let now = now_secs();
    let into_next = 1.0 - now.fract() + 0.01;
    tokio::time::sleep(Duration::from_secs_f64(into_next)).await;
}

#[test]
fn timebase_gate_table() {
    assert_eq!(timebase_gate(11, 10, false), TimebaseGate::Emit);
    assert_eq!(timebase_gate(11, 10, true), TimebaseGate::Emit);
    assert_eq!(timebase_gate(10, 10, false), TimebaseGate::Defer);
    assert_eq!(timebase_gate(10, 10, true), TimebaseGate::Drop);
    assert_eq!(timebase_gate(9, 10, false), TimebaseGate::Defer, "a clock stepped back");
    assert_eq!(timebase_gate(1, 0, false), TimebaseGate::Emit, "the first announce");
}

#[tokio::test]
async fn dropped_send_announce_future_still_caches_the_stamp_and_sends() {
    let gate = GatedGrind::default();
    let transport = emitting_transport("emit-dropped", StampPolicy::python_1_6_2(), gate.grind());
    let mut channel = capture_iface(&transport).await;
    let destination = transport.register_destination(emit_fixture_destination()).await;

    let waited =
        timeout(Duration::from_millis(50), transport.send_announce(&destination, None)).await;
    assert!(waited.is_err(), "send_announce waits for the stamp");
    assert!(destination.lock().await.stamp().is_none());
    gate.release();

    let packet = next_announce(&mut channel, EMIT_WAIT).await.expect("the announce is sent");
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));
    assert!(stamp_value_of(&packet).is_some(), "the announce carries the stamp");
    assert_eq!(gate.calls(), 1, "the registration grind served the announce");
}

#[tokio::test]
async fn register_and_concurrent_announces_grind_once() {
    let gate = GatedGrind::default();
    let transport = emitting_transport("emit-single", StampPolicy::python_1_6_2(), gate.grind());
    let mut channel = capture_iface(&transport).await;
    let destination = transport.register_destination(emit_fixture_destination()).await;

    let (first, second, third, ()) = tokio::join!(
        transport.try_send_announce(&destination, Some(b"first")),
        transport.try_send_announce(&destination, Some(b"second")),
        transport.try_send_announce(&destination, Some(b"third")),
        async {
            tokio::time::sleep(Duration::from_millis(100)).await;
            gate.release();
        },
    );
    assert!(first.is_ok() && second.is_ok() && third.is_ok(), "{first:?} {second:?} {third:?}");
    assert_eq!(gate.calls(), 1);

    let packet = next_announce(&mut channel, EMIT_WAIT).await.expect("one announce");
    let announce = DestinationAnnounce::validate(&packet).expect("valid announce");
    assert_eq!(announce.app_data, b"third", "the latest announce replaces the waiting ones");
    assert!(
        next_announce(&mut channel, Duration::from_millis(300)).await.is_none(),
        "the replaced announces are not sent"
    );
}

#[tokio::test]
async fn two_announces_in_one_second_get_distinct_timebases() {
    let transport =
        emitting_transport("emit-timebase", StampPolicy::disabled(), GatedGrind::default().grind());
    let mut channel = capture_iface(&transport).await;

    let mut same_second = None;
    for _ in 0..SAME_SECOND_ATTEMPTS {
        let destination = transport
            .add_destination(
                PrivateIdentity::new_from_rand(OsRng),
                DestinationName::new("emit", "timebase"),
            )
            .await;
        start_of_next_second().await;
        let started = now_secs().floor();
        let first = transport.try_send_announce(&destination, None).await;
        let second = transport.try_send_announce(&destination, None).await;
        let third = transport.try_send_announce(&destination, None).await;
        if now_secs().floor() == started {
            same_second = Some((destination, first, second, third));
            break;
        }
    }
    let (destination, first, second, third) =
        same_second.expect("three announce calls share a second within the attempts");
    let address = destination.lock().await.desc.address_hash;
    assert!(first.is_ok() && second.is_ok(), "{first:?} {second:?}");
    assert!(matches!(third, Err(RnsError::AnnounceThrottled)), "{third:?}");

    let first_packet =
        next_announce_of(&mut channel, address, EMIT_WAIT).await.expect("the first announce");
    let second_packet =
        next_announce_of(&mut channel, address, EMIT_WAIT).await.expect("the deferred announce");
    assert!(
        emitted_second(&second_packet) > emitted_second(&first_packet),
        "a deferred announce carries a later emission second"
    );
    assert!(
        next_announce_of(&mut channel, address, Duration::from_secs(3)).await.is_none(),
        "the dropped announce is never sent"
    );
    transport.stop().await;
}

#[tokio::test]
async fn path_response_updates_the_timebase_and_is_not_throttled() {
    let transport = emitting_transport(
        "emit-path-response",
        StampPolicy::disabled(),
        GatedGrind::default().grind(),
    );
    let mut channel = capture_iface(&transport).await;

    let mut same_second = None;
    for _ in 0..SAME_SECOND_ATTEMPTS {
        let destination = transport
            .add_destination(
                PrivateIdentity::new_from_rand(OsRng),
                DestinationName::new("emit", "pr"),
            )
            .await;
        let address = destination.lock().await.desc.address_hash;
        assert_eq!(destination.lock().await.announce_timebase(), 0);

        start_of_next_second().await;
        let started = now_secs().floor();
        for _ in 0..2 {
            super::links::announce_destination_as_path_response(
                &transport.announce_emitter,
                &destination,
            )
            .await
            .expect("a path response is sent");
            let packet = next_announce_of(&mut channel, address, EMIT_WAIT)
                .await
                .expect("the path response");
            assert_eq!(packet.context, PacketContext::PathResponse);
        }
        assert!(destination.lock().await.announce_timebase() >= started as u64);

        let sent = transport.try_send_announce(&destination, None).await;
        assert!(sent.is_ok(), "{sent:?}");
        if now_secs().floor() == started {
            same_second = Some(address);
            break;
        }
    }
    let address = same_second
        .expect("the path responses and the announce share a second within the attempts");
    assert!(
        next_announce_of(&mut channel, address, Duration::from_millis(500)).await.is_none(),
        "an announce in the path response's second is deferred"
    );
    let packet = next_announce_of(&mut channel, address, EMIT_WAIT).await.expect("the announce");
    assert_eq!(packet.context, PacketContext::None);
    transport.stop().await;
}

#[tokio::test]
async fn path_request_before_the_stamp_is_skipped_then_answered() {
    let gate = GatedGrind::default();
    let transport = emitting_transport("emit-pr", StampPolicy::python_1_6_2(), gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    let address = destination.lock().await.desc.address_hash;
    let mut channel = transport.iface_manager().lock().await.new_channel(16);
    let iface = *channel.address();
    let mut sender = super::path_requests::PathRequests::new(
        "",
        Some(AddressHash::new_from_rand(OsRng)),
        16,
        16,
        30,
    );

    let early = sender.generate(&address, Some(vec![0x5a; crate::hash::ADDRESS_HASH_SIZE]));
    handle_path_request(&early, &mut transport.get_handler().lock().await, iface).await;
    assert!(
        timeout(Duration::from_millis(200), channel.tx_channel.recv()).await.is_err(),
        "no path response while the stamp grinds"
    );

    gate.release();
    wait_for_stamp(&destination).await;
    let late = sender.generate(&address, Some(vec![0x5b; crate::hash::ADDRESS_HASH_SIZE]));
    handle_path_request(&late, &mut transport.get_handler().lock().await, iface).await;
    let message = timeout(EMIT_WAIT, channel.tx_channel.recv())
        .await
        .expect("a path response")
        .expect("iface open");
    assert_eq!(message.packet.context, PacketContext::PathResponse);
    assert!(stamp_value_of(&message.packet).is_some(), "the path response carries the stamp");
}

#[tokio::test]
async fn register_turns_on_emit_stamp_only_when_the_policy_emits() {
    let gate = GatedGrind::default();
    let emitting = emitting_transport("emit-on", StampPolicy::python_1_6_2(), gate.grind());
    let destination = emitting.register_destination(emit_fixture_destination()).await;
    assert!(destination.lock().await.emit_stamp());

    let idle = GatedGrind::default();
    let disabled = emitting_transport("emit-off", StampPolicy::disabled(), idle.grind());
    let plain = disabled.register_destination(emit_fixture_destination()).await;
    assert!(!plain.lock().await.emit_stamp(), "a policy that does not emit leaves it off");
    let mut manual = emit_fixture_destination();
    manual.set_stamp(emit_fixture_stamp()).expect("fixture stamp");
    manual.set_emit_stamp(true);
    let manual = disabled.register_destination(manual).await;
    assert!(manual.lock().await.emit_stamp(), "nor does it turn a caller's stamping off");
    disabled.try_send_announce(&manual, None).await.expect("a manually stamped announce");
    assert_eq!(idle.calls(), 0, "nothing is ground under a policy that does not emit");
    emitting.stop().await;
    disabled.stop().await;
}

#[tokio::test]
async fn disabled_policy_grinds_nothing_for_a_stampless_destination() {
    let idle = GatedGrind::default();
    let transport = emitting_transport("emit-off-stampless", StampPolicy::disabled(), idle.grind());
    let mut registered = emit_fixture_destination();
    registered.set_emit_stamp(true);
    let registered = transport.register_destination(registered).await;
    let unregistered = Arc::new(Mutex::new(emit_fixture_destination()));
    unregistered.lock().await.set_emit_stamp(true);

    for destination in [&registered, &unregistered] {
        let sent = timeout(EMIT_WAIT, transport.try_send_announce(destination, None))
            .await
            .expect("the announce fails at once");
        assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{sent:?}");
    }
    assert!(
        transport.announce_emitter.stamp_wait(&registered).await.is_none(),
        "a shared-instance announce does not wait on a grind"
    );
    assert_eq!(idle.calls(), 0, "nothing is ground under a policy that does not emit");
    transport.stop().await;
}

#[tokio::test]
async fn one_grind_runs_at_a_time_across_destinations() {
    let gate = GatedGrind::default();
    let transport = emitting_transport("emit-permit", StampPolicy::python_1_6_2(), gate.grind());
    let first = transport.register_destination(emit_fixture_destination()).await;
    let second = transport
        .add_destination(PrivateIdentity::new_from_rand(OsRng), DestinationName::new("emit", "two"))
        .await;
    assert!(second.lock().await.emit_stamp());

    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(gate.calls(), 1, "the second grind waits for the first one's permit");

    gate.release();
    wait_for_stamp(&first).await;
    timeout(EMIT_WAIT, async {
        while gate.calls() < 2 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the second grind runs once the first is done");
    transport.stop().await;
}

#[tokio::test]
async fn register_seeds_a_higher_policy_destination_value() {
    let gate = GatedGrind::default();
    let higher = StampPolicy::python_1_6_2().with_destination_value(30.0).expect("value 30");
    let transport = emitting_transport("emit-value", higher, gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    assert_eq!(destination.lock().await.target_value(), 30.0);
    let mut own = emit_fixture_destination();
    own.set_target_value(40.0).expect("value 40");
    let own = transport.register_destination(own).await;
    assert_eq!(own.lock().await.target_value(), 40.0, "a higher own value is kept");
    transport.stop().await;

    let lower = StampPolicy::python_1_6_2().with_destination_value(10.0).expect("value 10");
    let transport = emitting_transport("emit-value-low", lower, gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    assert_eq!(destination.lock().await.target_value(), crate::stamp::DESTINATION_VALUE);
    transport.stop().await;
}

#[tokio::test]
async fn send_announce_grinds_for_an_unregistered_destination() {
    let gate = GatedGrind::default();
    let transport =
        emitting_transport("emit-unregistered", StampPolicy::python_1_6_2(), gate.grind());
    let destination = Arc::new(Mutex::new(emit_fixture_destination()));

    let (sent, ()) = tokio::join!(transport.try_send_announce(&destination, None), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        gate.release();
    });
    sent.expect("the announce is sent once the stamp is ground");
    assert!(destination.lock().await.emit_stamp());
    assert_eq!(destination.lock().await.stamp(), Some(&emit_fixture_stamp()));
    assert_eq!(gate.calls(), 1);
}

#[tokio::test]
async fn stop_cancels_an_inflight_grind_within_the_budget() {
    let gate = GatedGrind::default();
    let transport = emitting_transport("emit-stop", StampPolicy::python_1_6_2(), gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;

    let (sent, stopped_in) = tokio::join!(transport.try_send_announce(&destination, None), async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let started = Instant::now();
        transport.stop().await;
        started.elapsed()
    });
    assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{sent:?}");
    assert!(gate.saw_cancel.load(Ordering::SeqCst), "the grind saw the cancel");
    assert!(
        stopped_in < Duration::from_secs(2),
        "the grind stops well inside the 5 s stop budget, took {stopped_in:?}"
    );
    assert!(
        matches!(
            transport.try_send_announce(&destination, None).await,
            Err(RnsError::StampUnavailable)
        ),
        "no grind starts on a stopped transport"
    );
}

#[tokio::test]
async fn two_python_1_6_2_transports_interoperate() {
    let mut stamped = emit_fixture_destination();
    stamped.set_stamp(emit_fixture_stamp()).expect("fixture stamp");
    let address = stamped.desc.address_hash;

    let listener_transport = emitting_transport(
        "emit-interop-listener",
        StampPolicy::python_1_6_2(),
        GatedGrind::default().grind(),
    );
    let port = free_loopback_port().await;
    let server = TcpServer::new(format!("127.0.0.1:{port}"), listener_transport.iface_manager());
    let status = server.runtime_status_handle();
    listener_transport.iface_manager().lock().await.spawn(server, TcpServer::spawn);
    wait_until(
        "listener to listen",
        || status.to_json()["listener_state"].as_str() == Some("listening"),
        || status.to_json().to_string(),
    )
    .await;

    let connector_transport = emitting_transport(
        "emit-interop-connector",
        StampPolicy::python_1_6_2(),
        GatedGrind::default().grind(),
    );
    let mut announces = connector_transport.recv_announces().await;
    let client = TcpClient::new(format!("127.0.0.1:{port}"));
    let client_status = client.runtime_status_handle();
    let context = connector_transport.iface_manager().lock().await.new_context(client);
    tokio::spawn(TcpClient::spawn(context));
    wait_until(
        "connector to connect",
        || client_status.to_json()["stream_state"].as_str() == Some("connected"),
        || client_status.to_json().to_string(),
    )
    .await;
    wait_until(
        "listener to accept",
        || status.to_json()["accepted_connections"].as_u64() == Some(1),
        || status.to_json().to_string(),
    )
    .await;

    let destination = listener_transport.register_destination(stamped).await;
    listener_transport.try_send_announce(&destination, Some(b"interop")).await.expect("announce");
    let desc = learn_announce(&mut announces, &address).await;
    assert_eq!(desc.address_hash, address, "the enforcing peer accepts the stamped announce");

    timeout(STOP_TIMEOUT, connector_transport.stop()).await.expect("connector stop");
    timeout(STOP_TIMEOUT, listener_transport.stop()).await.expect("listener stop");
}
