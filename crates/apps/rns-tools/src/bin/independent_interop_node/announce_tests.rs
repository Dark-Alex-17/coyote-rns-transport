use super::*;
use rand_core::OsRng;
use rns_transport::destination::DestinationName;
use rns_transport::identity::PrivateIdentity;
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::TransportConfig;
use std::time::{SystemTime, UNIX_EPOCH};

/// How often the throttle test retries a call sequence that a stalled host spread over two
/// seconds.
const SAME_SECOND_ATTEMPTS: usize = 5;

/// `log::set_logger` takes one logger per process, so the first test to need it installs
/// the capture and later callers reuse it; each test filters by its own destination.
static LOG_RECORDS: std::sync::Mutex<Vec<(log::Level, String)>> = std::sync::Mutex::new(Vec::new());

struct LogCapture;

impl log::Log for LogCapture {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        let mut records = LOG_RECORDS.lock().expect("test log store");
        records.push((record.level(), format!("{}", record.args())));
    }

    fn flush(&self) {}
}

fn install_log_capture() {
    static CAPTURE: LogCapture = LogCapture;
    // A second install reports `SetLoggerError`; the first install's store is the shared one.
    let _ = log::set_logger(&CAPTURE);
    log::set_max_level(log::LevelFilter::Debug);
}

fn records_containing(needle: &str) -> Vec<(log::Level, String)> {
    LOG_RECORDS
        .lock()
        .expect("test log store")
        .iter()
        .filter(|(_, message)| message.contains(needle))
        .cloned()
        .collect()
}

fn wall_secs() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).expect("clock after the epoch").as_secs_f64()
}

/// Sleeps into the next whole second, so calls made right after share one second unless
/// the host stalls for most of it.
async fn start_of_next_second() {
    let into_next = 1.0 - wall_secs().fract() + 0.01;
    tokio::time::sleep(Duration::from_secs_f64(into_next)).await;
}

/// Matches the node's own transport, which runs without stamps.
fn interop_transport() -> Transport {
    let mut config =
        TransportConfig::new("interop-announce", &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::disabled());
    Transport::new(config)
}

#[test]
fn a_sent_or_deferred_announce_replies_queued() {
    assert_eq!(
        announce_reply(AnnounceOutcome::of(Some(Ok(())))),
        Ok(json!({"announced": true, "status": "queued"}))
    );
}

#[test]
fn a_throttled_announce_replies_throttled() {
    assert_eq!(
        announce_reply(AnnounceOutcome::of(Some(Err(RnsError::AnnounceThrottled)))),
        Ok(json!({"announced": false, "status": "throttled"}))
    );
}

#[test]
fn other_errors_fail_the_call() {
    let reply = announce_reply(AnnounceOutcome::of(Some(Err(RnsError::StampUnavailable))));
    assert!(
        matches!(&reply, Err(message) if message.starts_with("announce not sent: ")),
        "{reply:?}"
    );
}

#[test]
fn throttled_and_pending_log_at_debug_and_queued_and_failed_are_not_logged() {
    assert_eq!(level_of(&AnnounceOutcome::Queued), None);
    assert_eq!(level_of(&AnnounceOutcome::Throttled), Some(log::Level::Debug));
    assert_eq!(level_of(&AnnounceOutcome::Pending), Some(log::Level::Debug));
    assert_eq!(level_of(&AnnounceOutcome::Failed(RnsError::NoPath)), None);
}

/// The wait the announce call puts on a send that never finishes ends exactly at
/// [`ANNOUNCE_RPC_WAIT`], and the `None` it yields replies `pending`, logged at debug.
/// No public seam makes `try_send_announce` itself pend short of a real stamp grind.
#[tokio::test(start_paused = true)]
async fn a_send_that_never_finishes_is_abandoned_at_the_wait_and_replies_pending() {
    let started = tokio::time::Instant::now();
    let sent: Option<Result<(), RnsError>> =
        bounded(ANNOUNCE_RPC_WAIT, std::future::pending()).await;
    assert_eq!(started.elapsed(), ANNOUNCE_RPC_WAIT);

    let outcome = AnnounceOutcome::of(sent);
    assert_eq!(level_of(&outcome), Some(log::Level::Debug));
    assert_eq!(announce_reply(outcome), Ok(json!({"announced": false, "status": "pending"})));
}

#[tokio::test(start_paused = true)]
async fn a_send_that_finishes_just_inside_the_wait_is_not_abandoned() {
    let just_inside = ANNOUNCE_RPC_WAIT - Duration::from_millis(1);
    let sent = bounded(ANNOUNCE_RPC_WAIT, async {
        tokio::time::sleep(just_inside).await;
        Ok::<(), RnsError>(())
    })
    .await;
    assert_eq!(
        announce_reply(AnnounceOutcome::of(sent)),
        Ok(json!({"announced": true, "status": "queued"}))
    );
}

/// Two announce calls in one second are sent and deferred, both replying `queued`; the
/// third, while the deferred one waits, replies `throttled` and is logged at debug, not warn.
#[tokio::test]
async fn back_to_back_announce_calls_reply_queued_queued_then_throttled() {
    install_log_capture();
    let transport = interop_transport();

    let mut same_second = None;
    for _ in 0..SAME_SECOND_ATTEMPTS {
        let destination = transport
            .add_destination(
                PrivateIdentity::new_from_rand(OsRng),
                DestinationName::new("interop", "announce"),
            )
            .await;
        start_of_next_second().await;
        let started = wall_secs().floor();
        let mut replies = Vec::new();
        for _ in 0..3 {
            replies.push(announce(&transport, &destination, &json!({})).await);
        }
        if wall_secs().floor() == started {
            same_second = Some((destination, replies));
            break;
        }
    }
    let (destination, replies) =
        same_second.expect("three announce calls share a second within the attempts");
    assert_eq!(
        replies,
        vec![
            Ok(json!({"announced": true, "status": "queued"})),
            Ok(json!({"announced": true, "status": "queued"})),
            Ok(json!({"announced": false, "status": "throttled"})),
        ]
    );
    let address = destination.lock().await.desc.address_hash.to_string();
    let lines = records_containing(&format!("announce of {address}"));
    assert_eq!(lines.len(), 1, "only the throttled call is logged: {lines:?}");
    assert_eq!(lines[0].0, log::Level::Debug, "{lines:?}");
    assert!(lines[0].1.contains("already deferred"), "{lines:?}");
    transport.stop().await;
}
