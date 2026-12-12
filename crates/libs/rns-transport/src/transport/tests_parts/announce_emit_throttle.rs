// The same-second throttle of `RNS/Destination.py:299-311` on the transport's own announces,
// and the path responses that are exempt from it but still record their timebase. The
// fixtures live in `announce_emit_transport.rs`, which shares this tests module.

use super::announce_emit::{timebase_gate, TimebaseGate};

/// How often a throttle test retries a call sequence that a stalled host spread over two
/// seconds.
const SAME_SECOND_ATTEMPTS: usize = 5;

fn emitted_second(packet: &Packet) -> u64 {
    let announce = DestinationAnnounce::validate(packet).expect("valid announce");
    super::path_table::random_blob_timebase(&announce.random_blob)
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
#[deny(clippy::await_holding_invalid_type)]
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
#[deny(clippy::await_holding_invalid_type)]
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
    // The unstamped requests below would be dropped by an enforcing receiver.
    let policy = StampPolicy::python_1_6_2().enforce(false);
    let transport = emitting_transport("emit-pr", policy, gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    let address = destination.lock().await.desc.address_hash;
    let mut channel = transport.iface_manager().lock().await.new_channel(16);
    let iface = *channel.address();
    let mut sender = super::path_requests::PathRequests::new(
        "",
        AddressHash::new_from_rand(OsRng),
        true,
        16,
        16,
        30,
    );

    let early = sender.generate(&address, Some(vec![0x5a; crate::hash::ADDRESS_HASH_SIZE]), None);
    handle_path_request(&early, &mut transport.get_handler().lock().await, iface).await;
    assert!(
        timeout(Duration::from_millis(200), channel.tx_channel.recv()).await.is_err(),
        "no path response while the stamp grinds"
    );

    gate.release();
    wait_for_stamp(&destination).await;
    let late = sender.generate(&address, Some(vec![0x5b; crate::hash::ADDRESS_HASH_SIZE]), None);
    handle_path_request(&late, &mut transport.get_handler().lock().await, iface).await;
    let message = timeout(EMIT_WAIT, channel.tx_channel.recv())
        .await
        .expect("a path response")
        .expect("iface open");
    assert_eq!(message.packet.context, PacketContext::PathResponse);
    assert!(stamp_value_of(&message.packet).is_some(), "the path response carries the stamp");
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn stop_drops_a_deferred_announce_and_returns_promptly() {
    install_test_logger();
    let name = "emit-defer-stop";
    let transport =
        emitting_transport(name, StampPolicy::disabled(), GatedGrind::default().grind());
    let mut channel = capture_iface(&transport).await;

    let mut deferred = None;
    for _ in 0..SAME_SECOND_ATTEMPTS {
        let destination = transport
            .add_destination(
                PrivateIdentity::new_from_rand(OsRng),
                DestinationName::new("emit", "deferstop"),
            )
            .await;
        start_of_next_second().await;
        let started = now_secs().floor();
        let first = transport.try_send_announce(&destination, None).await;
        let second = transport.try_send_announce(&destination, None).await;
        if now_secs().floor() == started {
            deferred = Some((destination, first, second));
            break;
        }
    }
    let (destination, first, second) =
        deferred.expect("two announce calls share a second within the attempts");
    let address = destination.lock().await.desc.address_hash;
    assert!(first.is_ok() && second.is_ok(), "{first:?} {second:?}");
    next_announce_of(&mut channel, address, EMIT_WAIT).await.expect("the first announce");

    timeout(STOP_TIMEOUT, transport.stop()).await.expect("stop returns with an announce deferred");
    assert!(
        next_announce_of(&mut channel, address, Duration::from_secs(3)).await.is_none(),
        "the deferred announce is not sent after the stop"
    );
    timeout(EMIT_WAIT, async {
        while deferred_drops_for(name).is_empty() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the deferred announce logs its drop");
}

#[tokio::test]
async fn unsent_throttled_and_stampless_announces_log_at_debug() {
    install_test_logger();
    let name = "emit-unsent-levels";
    let transport =
        emitting_transport(name, StampPolicy::disabled(), GatedGrind::default().grind());
    let address = AddressHash::new_from_rand(OsRng);

    transport.announce_emitter.log_unsent(address, Err(RnsError::AnnounceThrottled));
    transport.announce_emitter.log_unsent(address, Err(RnsError::StampUnavailable));
    transport.announce_emitter.log_unsent(address, Err(RnsError::InvalidStamp));

    let records = unsent_announces_for(name);
    let level_of = |needle: &str| {
        records.iter().find(|(_, record)| record.contains(needle)).map(|(level, _)| *level)
    };
    assert_eq!(level_of("AnnounceThrottled"), Some(log::Level::Debug), "{records:?}");
    assert_eq!(level_of("StampUnavailable"), Some(log::Level::Debug), "{records:?}");
    assert_eq!(level_of("InvalidStamp"), Some(log::Level::Warn), "{records:?}");
    transport.stop().await;
}
