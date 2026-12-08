use super::*;
use crate::test_log;
use rand_core::OsRng;
use rns_transport::destination::DestinationName;
use rns_transport::identity::PrivateIdentity;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::TransportConfig;
use std::time::{SystemTime, UNIX_EPOCH};

/// How often the throttle test retries a call sequence that a stalled host spread over two
/// seconds.
const SAME_SECOND_ATTEMPTS: usize = 5;

fn wall_secs() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after the epoch").as_secs_f64()
}

/// Sleeps into the next whole second, so calls made right after share one second unless
/// the host stalls for most of it.
async fn start_of_next_second() {
    let into_next = 1.0 - wall_secs().fract() + 0.01;
    tokio::time::sleep(Duration::from_secs_f64(into_next)).await;
}

/// A transport without stamps, so an announce is built at once instead of after a grind.
fn stampless_transport(name: &str) -> Transport {
    let mut config = TransportConfig::new(name, &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::disabled());
    Transport::new(config)
}

async fn fresh_destination(
    transport: &Transport,
) -> Arc<tokio::sync::Mutex<SingleInputDestination>> {
    transport
        .add_destination(
            PrivateIdentity::new_from_rand(OsRng),
            DestinationName::new("daemon", "announcesend"),
        )
        .await
}

#[test]
fn a_sent_or_deferred_announce_is_queued() {
    assert!(matches!(AnnounceSendOutcome::of(Some(Ok(()))), AnnounceSendOutcome::Queued));
}

#[test]
fn a_throttled_announce_is_not_a_failure() {
    assert!(matches!(
        AnnounceSendOutcome::of(Some(Err(RnsError::AnnounceThrottled))),
        AnnounceSendOutcome::Throttled
    ));
}

#[test]
fn an_elapsed_wait_is_pending() {
    assert!(matches!(AnnounceSendOutcome::of(None), AnnounceSendOutcome::Pending));
}

#[test]
fn a_stampless_announce_is_not_a_failure() {
    assert!(matches!(
        AnnounceSendOutcome::of(Some(Err(RnsError::StampUnavailable))),
        AnnounceSendOutcome::StampUnavailable
    ));
}

#[test]
fn other_errors_are_failures() {
    assert!(matches!(
        AnnounceSendOutcome::of(Some(Err(RnsError::NoPath))),
        AnnounceSendOutcome::Failed(RnsError::NoPath)
    ));
}

#[test]
fn only_a_failure_is_logged_at_warn_and_a_queued_announce_is_not_logged() {
    assert_eq!(level_of(&AnnounceSendOutcome::Queued), None);
    assert_eq!(level_of(&AnnounceSendOutcome::Throttled), Some(log::Level::Debug));
    assert_eq!(level_of(&AnnounceSendOutcome::StampUnavailable), Some(log::Level::Debug));
    assert_eq!(level_of(&AnnounceSendOutcome::Pending), Some(log::Level::Debug));
    assert_eq!(level_of(&AnnounceSendOutcome::Failed(RnsError::NoPath)), Some(log::Level::Warn));
}

/// The wait `try_announce_logged` puts on a send that never finishes ends exactly at
/// [`ANNOUNCE_SEND_WAIT`], and the `None` it yields is a pending outcome logged at debug.
/// No public seam makes `try_send_announce` itself pend short of a real stamp grind.
#[tokio::test(start_paused = true)]
async fn a_send_that_never_finishes_is_abandoned_at_the_wait_and_logged_pending_at_debug() {
    let started = tokio::time::Instant::now();
    let result: Option<Result<(), RnsError>> =
        bounded(ANNOUNCE_SEND_WAIT, std::future::pending()).await;
    assert_eq!(started.elapsed(), ANNOUNCE_SEND_WAIT);

    let outcome = AnnounceSendOutcome::of(result);
    assert!(matches!(outcome, AnnounceSendOutcome::Pending), "{outcome:?}");
    assert_eq!(level_of(&outcome), Some(log::Level::Debug));
}

#[tokio::test(start_paused = true)]
async fn a_send_that_finishes_just_inside_the_wait_is_not_abandoned() {
    let just_inside = ANNOUNCE_SEND_WAIT - Duration::from_millis(1);
    let result = bounded(ANNOUNCE_SEND_WAIT, async {
        tokio::time::sleep(just_inside).await;
        Ok::<(), RnsError>(())
    })
    .await;
    assert!(matches!(AnnounceSendOutcome::of(result), AnnounceSendOutcome::Queued));
}

/// Two announces in one second are sent and deferred, both queued and so not logged; the
/// third, while the deferred one waits, is throttled and logged at debug, not warn.
#[tokio::test]
async fn back_to_back_announces_are_queued_queued_then_throttled_at_debug() {
    test_log::install();
    let transport = stampless_transport("daemon-announce-throttle");

    let mut same_second = None;
    for attempt in 0..SAME_SECOND_ATTEMPTS {
        let destination = fresh_destination(&transport).await;
        let what = format!("throttle-probe-{attempt} announce");
        start_of_next_second().await;
        let started = wall_secs().floor();
        let mut lines_after_each = Vec::new();
        for _ in 0..3 {
            try_announce_logged(&transport, &destination, None, &what).await;
            lines_after_each.push(test_log::records_containing(&what));
        }
        if wall_secs().floor() == started {
            same_second = Some(lines_after_each);
            break;
        }
    }
    let lines_after_each =
        same_second.expect("three announce calls share a second within the attempts");
    assert!(lines_after_each[0].is_empty(), "the sent announce is queued: {lines_after_each:?}");
    assert!(
        lines_after_each[1].is_empty(),
        "the deferred announce is queued: {lines_after_each:?}"
    );
    let throttled = &lines_after_each[2];
    assert_eq!(throttled.len(), 1, "{throttled:?}");
    assert_eq!(throttled[0].0, log::Level::Debug, "{throttled:?}");
    assert!(throttled[0].1.contains("already deferred"), "{throttled:?}");
    transport.stop().await;
}

#[tokio::test]
async fn an_announce_too_large_to_send_is_logged_at_warn() {
    test_log::install();
    let transport = stampless_transport("daemon-announce-too-large");
    let destination = fresh_destination(&transport).await;
    let what = "too-large-probe announce";

    try_announce_logged(&transport, &destination, Some(&[0u8; 1024]), what).await;

    let lines = test_log::records_containing(what);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].0, log::Level::Warn, "{lines:?}");
    assert!(lines[0].1.contains("not sent"), "{lines:?}");
    transport.stop().await;
}

#[tokio::test]
async fn an_announce_after_the_stop_is_stampless_and_logged_at_debug() {
    test_log::install();
    let transport = stampless_transport("daemon-announce-after-stop");
    let destination = fresh_destination(&transport).await;
    let what = "after-stop-probe announce";
    transport.stop().await;

    try_announce_logged(&transport, &destination, None, what).await;

    let lines = test_log::records_containing(what);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].0, log::Level::Debug, "{lines:?}");
    assert!(lines[0].1.contains(&RnsError::StampUnavailable.to_string()), "{lines:?}");
}
