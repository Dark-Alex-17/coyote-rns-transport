// Where a stamp job meets what it does not control: a grind that returns a stamp of the
// wrong length, and a stop that lands while shared-instance announces wait for a grind.
// The fixtures live in `announce_emit_transport.rs` and
// `two_transport_shared_instance_stamped_announce.rs`, which share this tests module.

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
