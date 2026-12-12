// Where a stamp job meets what it does not control: a grind that returns a stamp of the
// wrong length or fails, a grind that holds the one permit longer than another
// destination waits for it, and a stop that lands while shared-instance announces wait
// for a grind.
// The fixtures live in `announce_emit_transport.rs` and
// `two_transport_shared_instance_stamped_announce.rs`, which share this tests module.

use crate::stamp::GrindError;

/// An emitting transport whose grinds wait at most `permit_wait` for the grind permit.
fn emitting_transport_with_permit_wait(
    name: &str,
    grind: AnnounceGrind,
    permit_wait: Duration,
) -> Transport {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    Transport::with_announce_grind_and_permit_wait(config, grind, permit_wait)
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn wrong_length_stamp_from_the_grind_ends_the_job_without_a_stamp() {
    install_test_logger();
    let name = "emit-short-stamp";
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let short: AnnounceGrind = Arc::new(move |_material, _value, _options| {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(GrindOutcome::Found((vec![0; 13], 25.0)))
    });
    let transport = emitting_transport(name, StampPolicy::python_1_6_2(), short);
    let destination = Arc::new(Mutex::new(emit_fixture_destination()));

    let sent = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
        .await
        .expect("the waiting announce returns");
    assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{sent:?}");
    assert!(destination.lock().await.stamp().is_none());
    let warns = stamp_job_warns_for(name);
    assert!(
        warns.iter().any(|record| record.contains("returned 13 bytes, not a 14-byte stamp")),
        "{warns:?}"
    );

    let again = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
        .await
        .expect("the next announce returns");
    assert!(matches!(again, Err(RnsError::StampUnavailable)), "{again:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 2, "the job ended, so the next announce grinds anew");
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_deadline_expired_grind_warns_and_a_cancelled_one_does_not() {
    install_test_logger();
    for (name, outcome, warned) in [
        ("emit-deadline-expired", GrindOutcome::DeadlineExpired, true),
        ("emit-grind-cancelled", GrindOutcome::Cancelled, false),
    ] {
        let ended: AnnounceGrind =
            Arc::new(move |_material, _value, _options| Ok(outcome.clone()));
        let transport = emitting_transport(name, StampPolicy::python_1_6_2(), ended);
        let destination = Arc::new(Mutex::new(emit_fixture_destination()));

        let sent = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
            .await
            .expect("the waiting announce returns");
        assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{name}: {sent:?}");
        let warns = stamp_job_warns_for(name);
        assert_eq!(
            warns.iter().any(|record| record.contains("ran past a deadline")),
            warned,
            "{name}: {warns:?}"
        );
        assert_eq!(warns.is_empty(), !warned, "{name}: {warns:?}");
        transport.stop().await;
    }
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_grind_holding_the_permit_past_the_wait_fails_the_next_destinations_first_announce() {
    install_test_logger();
    let name = "emit-permit-wait";
    let permit_wait = Duration::from_millis(300);
    let gate = GatedGrind::default();
    let transport = emitting_transport_with_permit_wait(name, gate.grind(), permit_wait);
    let held = transport
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("emit", "held"),
        )
        .await;
    gate.wait_for_calls(1).await;
    let destination = Arc::new(Mutex::new(emit_fixture_destination()));

    let started = Instant::now();
    let sent = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
        .await
        .expect("the announce gives up waiting for the permit");
    assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{sent:?}");
    assert!(started.elapsed() >= permit_wait, "it waited the whole permit wait first");
    assert_eq!(gate.calls(), 1, "the second destination never started its grind");
    let warns = stamp_job_warns_for(name);
    assert!(
        warns.iter().any(|record| record.contains("behind another destination's grind")),
        "{warns:?}"
    );

    gate.release();
    // The fixture stamp is not valid for the held destination, so its job ends without
    // one. An announce of it returns once that job has ended, by which time the grind
    // has dropped its permit, so the next grind does not wait behind it.
    let held_sent = timeout(EMIT_WAIT, transport.try_send_announce(&held, None))
        .await
        .expect("the held destination's announce returns once released");
    assert!(matches!(held_sent, Err(RnsError::StampUnavailable)), "{held_sent:?}");
    let calls = gate.calls();
    let again = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
        .await
        .expect("the next announce returns");
    assert!(again.is_ok(), "{again:?}");
    assert_eq!(gate.calls(), calls + 1, "the next announce started a new grind");
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn a_failed_grind_releases_the_permit_for_the_next_destination() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let stamp = emit_fixture_stamp();
    let stamp_value = emit_fixture_stamp_value();
    let fails_first: AnnounceGrind = Arc::new(move |_material, _value, _options| {
        if counted.fetch_add(1, Ordering::SeqCst) == 0 {
            Err(GrindError::WorkerPanicked)
        } else {
            Ok(GrindOutcome::Found((stamp.to_vec(), stamp_value)))
        }
    });
    let transport =
        emitting_transport_with_permit_wait("emit-failed-grind", fails_first, EMIT_WAIT / 4);
    let first = Arc::new(Mutex::new(SingleInputDestination::new(
        PrivateIdentity::new_from_rand(OsRng),
        DestinationName::new("emit", "fails"),
    )));
    let failed = timeout(EMIT_WAIT, transport.try_send_announce(&first, None))
        .await
        .expect("the failed grind's announce returns");
    assert!(matches!(failed, Err(RnsError::StampUnavailable)), "{failed:?}");

    let destination = Arc::new(Mutex::new(emit_fixture_destination()));
    let sent = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
        .await
        .expect("the next destination's announce returns");
    assert!(sent.is_ok(), "{sent:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    transport.stop().await;
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
async fn stop_during_a_shared_instance_stamp_wait_returns_promptly_and_sends_nothing() {
    let server = stamping_shared_instance_server().await;
    let mut server_announces = server.transport.recv_announces().await;
    let gate = GatedGrind::default();
    let client = stamping_shared_instance_client("stamped-stop-wait", &server, gate.grind()).await;
    client.transport.register_destination(emit_fixture_destination()).await;
    gate.wait_for_calls(1).await;

    let reannounce = client.transport.announce_destinations_to_shared_instance();
    tokio::pin!(reannounce);
    assert!(
        timeout(
            super::links::SHARED_INSTANCE_REGISTRATION_ANNOUNCE_DELAY.saturating_mul(2),
            &mut reannounce
        )
        .await
        .is_err(),
        "the re-announce waits for the stamp"
    );

    timeout(STOP_TIMEOUT, client.transport.stop()).await.expect("client stop completes");
    let announced = timeout(Duration::from_secs(1), reannounce)
        .await
        .expect("the re-announce returns once the transport stops");
    assert_eq!(announced, 0);
    assert!(gate.saw_cancel.load(Ordering::SeqCst), "the grind saw the cancel");
    assert!(
        timeout(Duration::from_millis(500), server_announces.recv()).await.is_err(),
        "neither the registration announce nor the re-announce is sent"
    );

    timeout(STOP_TIMEOUT, server.transport.stop()).await.expect("shared instance stop completes");
}
