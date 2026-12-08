// How the transport's stamp jobs end at stop: an announce made after the stop returns at once,
// and a job aborted before it ever ran leaves nothing behind for the next announce to join.
// The fixtures live in `announce_emit_transport.rs`, which shares this tests module.

#[tokio::test]
async fn announce_after_stop_with_a_held_grind_returns_stamp_unavailable_at_once() {
    let gate = GatedGrind::default();
    let transport =
        emitting_transport("emit-stop-held", StampPolicy::python_1_6_2(), gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    timeout(EMIT_WAIT, async {
        while gate.calls() == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the registration grind starts");

    transport.stop().await;

    let sent = timeout(Duration::from_secs(1), transport.try_send_announce(&destination, None))
        .await
        .expect("an announce after stop returns at once");
    assert!(matches!(sent, Err(RnsError::StampUnavailable)), "{sent:?}");
    assert_eq!(gate.calls(), 1, "no grind starts on a stopped transport");
}

#[tokio::test]
async fn job_aborted_before_its_first_poll_leaves_no_job_behind() {
    let gate = GatedGrind::default();
    gate.release();
    let transport =
        emitting_transport("emit-abort-unpolled", StampPolicy::python_1_6_2(), gate.grind());
    // The current-thread runtime has not run the registration grind's task yet, so a
    // deadline already behind the timer's clock aborts it unpolled. A deadline of now
    // would round up to the next timer tick and yield, letting the task run first.
    let destination = transport.register_destination(emit_fixture_destination()).await;
    transport.announce_emitter.join_tasks(Instant::now() - Duration::from_secs(1)).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(gate.calls(), 0, "the aborted job never ground");

    let sent = timeout(EMIT_WAIT, transport.try_send_announce(&destination, None))
        .await
        .expect("the announce does not join the aborted job");
    assert!(sent.is_ok(), "{sent:?}");
    assert_eq!(gate.calls(), 1, "the announce started a fresh grind");
    transport.stop().await;
}
