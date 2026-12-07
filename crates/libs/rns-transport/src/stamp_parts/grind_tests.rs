use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use x25519_dalek::PublicKey;

use super::grind::run_workers;
use super::*;

const UNREACHABLE_COST: f64 = 60.0;
const STOP_WITHIN: Duration = Duration::from_millis(100);
/// Two workers keep the timing tests from oversubscribing a machine that runs many
/// tests at once.
const TIMING_WORKERS: usize = 2;

fn material(label: &str) -> Vec<u8> {
    Sha256::digest(label.as_bytes()).to_vec()
}

fn found<T: std::fmt::Debug>(outcome: Result<GrindOutcome<T>, GrindError>) -> T {
    match outcome {
        Ok(GrindOutcome::Found(found)) => found,
        other => panic!("expected a found result, got {other:?}"),
    }
}

#[test]
fn finds_a_cost_16_network_stamp() {
    let material = material("grind-network");
    let (stamp, value) =
        found(generate_stamp(&material, 16.0, 0, StampLength::Network, &GrindOptions::default()));
    assert_eq!(stamp.len(), 14);
    assert!(stamp_valid(&stamp, 16.0, &material));
    assert_eq!(value, stamp_value(&material, &stamp));
    assert!(value >= 16.0, "value {value}");
}

#[test]
fn finds_a_cost_12_network_stamp_on_four_workers() {
    let material = material("grind-four-workers");
    let options = GrindOptions::default().with_max_workers(4);
    let (stamp, value) = found(generate_stamp(&material, 12.0, 0, StampLength::Network, &options));
    assert!(stamp_valid(&stamp, 12.0, &material));
    assert_eq!(value, stamp_value(&material, &stamp));
}

#[test]
fn finds_an_expanded_discovery_stamp() {
    let material = material("grind-discovery");
    let (stamp, value) =
        found(generate_stamp(&material, 8.0, 20, StampLength::Discovery, &GrindOptions::default()));
    assert_eq!(stamp.len(), 32);
    let workblock = stamp_workblock(&material, 20);
    assert!(stamp_valid(&stamp, 8.0, &workblock));
    assert_eq!(value, stamp_value(&workblock, &stamp));
}

#[test]
fn finds_a_cost_12_5_stamped_key() {
    let material = material("grind-key");
    let key = found(generate_stamped_key(&material, 12.5, &GrindOptions::default()));
    assert_eq!(PublicKey::from(key.secret()), *key.public_key());
    assert!(stamp_valid(key.public_key().as_bytes(), 12.5, &material));
    assert_eq!(key.value(), stamp_value(&material, key.public_key().as_bytes()));
    assert!(key.value() >= 12.5, "value {}", key.value());
}

#[test]
fn stamped_key_debug_omits_the_secret() {
    let key = found(generate_stamped_key(b"", 0.0, &GrindOptions::default()));
    let debug = format!("{key:?}");
    let public_key = hex::encode(key.public_key().as_bytes());
    assert_eq!(
        debug,
        format!("StampedKey {{ public_key: {public_key:?}, value: {:?}, .. }}", key.value())
    );
    assert!(!debug.contains("secret"));
    assert!(!debug.contains(&hex::encode(key.secret().to_bytes())));
}

#[test]
fn zero_workers_clamp_to_one() {
    let options = GrindOptions::default().with_max_workers(0);
    assert_eq!(options.max_workers().get(), 1);
    let (stamp, _) = found(generate_stamp(b"one", 8.0, 0, StampLength::Network, &options));
    assert!(stamp_valid(&stamp, 8.0, b"one"));
}

#[test]
fn worker_counts_above_the_ceiling_clamp_to_256() {
    let options = GrindOptions::default().with_max_workers(usize::MAX);
    assert_eq!(options.max_workers().get(), 256);
    let (stamp, _) = found(generate_stamp(b"many", 0.0, 0, StampLength::Network, &options));
    assert!(stamp_valid(&stamp, 0.0, b"many"));
}

#[test]
fn a_panicking_worker_is_an_error() {
    let options = GrindOptions::default().with_max_workers(2);
    let outcome = run_workers::<(), _>(&options, || || panic!("worker panic under test"));
    assert!(matches!(outcome, Err(GrindError::WorkerPanicked)), "{outcome:?}");
}

#[test]
fn cancel_stops_a_stamp_grind_within_100_ms() {
    let cancel = CancelToken::new();
    let options =
        GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(cancel.clone());
    let grind = thread::spawn(move || {
        let outcome =
            generate_stamp(b"cancel", UNREACHABLE_COST, 0, StampLength::Network, &options);
        (outcome, Instant::now())
    });
    thread::sleep(Duration::from_millis(50));
    assert!(!grind.is_finished());
    let cancelled_at = Instant::now();
    cancel.cancel();
    let (outcome, returned_at) = grind.join().expect("grind thread");
    assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)));
    assert!(returned_at - cancelled_at < STOP_WITHIN, "{:?}", returned_at - cancelled_at);
}

#[test]
fn cancel_stops_a_key_grind_within_100_ms() {
    let cancel = CancelToken::new();
    let options =
        GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(cancel.clone());
    let grind = thread::spawn(move || {
        let outcome = generate_stamped_key(b"cancel", UNREACHABLE_COST, &options);
        (outcome, Instant::now())
    });
    thread::sleep(Duration::from_millis(50));
    assert!(!grind.is_finished());
    let cancelled_at = Instant::now();
    cancel.cancel();
    let (outcome, returned_at) = grind.join().expect("grind thread");
    assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)));
    assert!(returned_at - cancelled_at < STOP_WITHIN, "{:?}", returned_at - cancelled_at);
}

#[test]
fn cancel_stops_a_200_000_round_workblock_within_100_ms() {
    let cancel = CancelToken::new();
    let options =
        GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(cancel.clone());
    let grind = thread::spawn(move || {
        let outcome =
            generate_stamp(b"rounds", UNREACHABLE_COST, 200_000, StampLength::Discovery, &options);
        (outcome, Instant::now())
    });
    thread::sleep(Duration::from_millis(50));
    assert!(!grind.is_finished());
    let cancelled_at = Instant::now();
    cancel.cancel();
    let (outcome, returned_at) = grind.join().expect("grind thread");
    assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)), "{outcome:?}");
    assert!(returned_at - cancelled_at < STOP_WITHIN, "{:?}", returned_at - cancelled_at);
}

#[test]
fn already_cancelled_token_returns_promptly() {
    let cancel = CancelToken::new();
    cancel.cancel();
    let options = GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(cancel);
    let started = Instant::now();
    let outcome =
        generate_stamp(b"early", UNREACHABLE_COST, 200_000, StampLength::Discovery, &options);
    assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)));
    assert!(started.elapsed() < STOP_WITHIN, "{:?}", started.elapsed());
}

#[test]
fn deadline_stops_a_grind_within_100_ms() {
    let deadline = Instant::now() + Duration::from_millis(50);
    let options = GrindOptions::default().with_max_workers(TIMING_WORKERS).with_deadline(deadline);
    let stamp = generate_stamp(b"deadline", UNREACHABLE_COST, 0, StampLength::Network, &options);
    assert!(matches!(stamp, Ok(GrindOutcome::DeadlineExpired)));
    assert!(Instant::now() - deadline < STOP_WITHIN, "{:?}", Instant::now() - deadline);

    let deadline = Instant::now() + Duration::from_millis(50);
    let options = GrindOptions::default().with_max_workers(TIMING_WORKERS).with_deadline(deadline);
    let key = generate_stamped_key(b"deadline", UNREACHABLE_COST, &options);
    assert!(matches!(key, Ok(GrindOutcome::DeadlineExpired)));
    assert!(Instant::now() - deadline < STOP_WITHIN, "{:?}", Instant::now() - deadline);
}

#[test]
fn invalid_costs_are_errors() {
    let options = GrindOptions::default();
    for cost in [-1.0, f64::from(STAMP_COST_CAP) + 1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            generate_stamp(b"invalid", cost, 0, StampLength::Network, &options),
            Err(GrindError::InvalidCost(_))
        ));
        assert!(matches!(
            generate_stamped_key(b"invalid", cost, &options),
            Err(GrindError::InvalidCost(_))
        ));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn blocking_grind_leaves_a_current_thread_runtime_responsive() {
    let cancel = CancelToken::new();
    let options = GrindOptions::default().with_cancel(cancel.clone());
    let grind = tokio::task::spawn_blocking(move || {
        generate_stamp(b"tokio", UNREACHABLE_COST, 0, StampLength::Network, &options)
    });
    let mut interval = tokio::time::interval(Duration::from_millis(10));
    for _ in 0..5 {
        interval.tick().await;
    }
    assert!(!grind.is_finished());
    cancel.cancel();
    let outcome = grind.await.expect("blocking grind task");
    assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)));
}
