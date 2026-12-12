use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use x25519_dalek::PublicKey;

use super::grind::{panic_message, run_workers};
use super::*;

const UNREACHABLE_COST: f64 = 60.0;
const STOP_WITHIN: Duration = Duration::from_millis(100);
/// Two workers keep the timing tests from oversubscribing a machine that runs many
/// tests at once.
const TIMING_WORKERS: usize = 2;
/// Enough workers for the finding tests to stay quick without taking every core from
/// the timing tests in the same binary.
const FIND_WORKERS: usize = 4;
/// Ends a grind that would otherwise never stop, so a regression or a failed
/// precondition fails the test instead of hanging it.
const SAFETY_DEADLINE: Duration = Duration::from_secs(30);

/// Serializes the tests that time a grind's stop, so they do not slow each other past
/// `STOP_WITHIN`.
static TIMING: Mutex<()> = Mutex::new(());

/// Holds the timing lock; a test that panicked while holding it does not fail the rest.
fn timing() -> MutexGuard<'static, ()> {
    TIMING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn material(label: &str) -> Vec<u8> {
    Sha256::digest(label.as_bytes()).to_vec()
}

fn found<T: std::fmt::Debug>(outcome: Result<GrindOutcome<T>, GrindError>) -> T {
    match outcome {
        Ok(GrindOutcome::Found(found)) => found,
        other => panic!("expected a found result, got {other:?}"),
    }
}

fn find_options() -> GrindOptions {
    GrindOptions::default()
        .with_max_workers(FIND_WORKERS)
        .with_deadline(Instant::now() + SAFETY_DEADLINE)
}

fn cancellable_options(cancel: &CancelToken) -> GrindOptions {
    GrindOptions::default()
        .with_max_workers(TIMING_WORKERS)
        .with_deadline(Instant::now() + SAFETY_DEADLINE)
        .with_cancel(cancel.clone())
}

#[test]
fn finds_a_cost_16_network_stamp() {
    let material = material("grind-network");
    let (stamp, value) =
        found(generate_stamp(&material, 16.0, 0, StampLength::Network, &find_options()));
    assert_eq!(stamp.len(), 14);
    assert!(stamp_valid(&stamp, 16.0, &material));
    assert_eq!(value, stamp_value(&material, &stamp));
    assert!(value >= 16.0, "value {value}");
}

#[test]
fn finds_a_cost_12_network_stamp_on_four_workers() {
    let material = material("grind-four-workers");
    let options = find_options();
    assert_eq!(options.max_workers().get(), 4);
    let (stamp, value) = found(generate_stamp(&material, 12.0, 0, StampLength::Network, &options));
    assert!(stamp_valid(&stamp, 12.0, &material));
    assert_eq!(value, stamp_value(&material, &stamp));
}

#[test]
fn finds_an_expanded_discovery_stamp() {
    let material = material("grind-discovery");
    let (stamp, value) =
        found(generate_stamp(&material, 8.0, 20, StampLength::Discovery, &find_options()));
    assert_eq!(stamp.len(), 32);
    let workblock = stamp_workblock(&material, 20);
    assert!(stamp_valid(&stamp, 8.0, &workblock));
    assert_eq!(value, stamp_value(&workblock, &stamp));
}

#[test]
fn finds_a_cost_12_5_stamped_key() {
    let material = material("grind-key");
    let key = found(generate_stamped_key(&material, 12.5, &find_options()));
    assert_eq!(PublicKey::from(key.secret()), *key.public_key());
    assert!(stamp_valid(key.public_key().as_bytes(), 12.5, &material));
    assert_eq!(key.value(), stamp_value(&material, key.public_key().as_bytes()));
    assert!(key.value() >= 12.5, "value {}", key.value());
}

#[test]
fn stamped_key_debug_omits_the_secret() {
    let key = found(generate_stamped_key(b"", 0.0, &find_options()));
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
    let options = find_options().with_max_workers(0);
    assert_eq!(options.max_workers().get(), 1);
    let (stamp, _) = found(generate_stamp(b"one", 8.0, 0, StampLength::Network, &options));
    assert!(stamp_valid(&stamp, 8.0, b"one"));
}

#[test]
fn worker_counts_above_the_ceiling_clamp_to_256() {
    assert_eq!(MAX_WORKERS, 256);
    let options = GrindOptions::default().with_max_workers(usize::MAX);
    assert_eq!(options.max_workers().get(), MAX_WORKERS);
    let options = GrindOptions::default().with_max_workers(MAX_WORKERS + 1);
    assert_eq!(options.max_workers().get(), MAX_WORKERS);
}

#[test]
fn default_workers_stay_within_the_ceiling() {
    let workers = GrindOptions::default().max_workers().get();
    assert!((1..=MAX_WORKERS).contains(&workers), "{workers}");
}

#[test]
fn deadline_getter_returns_the_set_deadline() {
    let deadline = Instant::now();
    assert_eq!(GrindOptions::default().deadline(), None);
    assert_eq!(GrindOptions::default().with_deadline(deadline).deadline(), Some(deadline));
}

#[test]
fn cancel_getter_shares_the_set_token() {
    let cancel = CancelToken::new();
    let options = GrindOptions::default().with_cancel(cancel.clone());
    cancel.cancel();
    assert!(options.cancel().is_cancelled());
}

#[test]
fn a_panicking_worker_is_an_error() {
    let options = GrindOptions::default().with_max_workers(TIMING_WORKERS);
    let outcome = run_workers::<(), _>(&options, || || panic!("worker panic under test"));
    assert!(matches!(outcome, Err(GrindError::WorkerPanicked)), "{outcome:?}");
}

#[test]
fn panic_messages_read_str_and_string_payloads() {
    let literal: Box<dyn std::any::Any + Send> = Box::new("literal");
    let formatted: Box<dyn std::any::Any + Send> = Box::new(String::from("formatted"));
    let other: Box<dyn std::any::Any + Send> = Box::new(7_u8);
    assert_eq!(panic_message(&*literal), "literal");
    assert_eq!(panic_message(&*formatted), "formatted");
    assert_eq!(panic_message(&*other), "non-string panic payload");
}

#[test]
fn cancel_stops_a_stamp_grind_within_100_ms() {
    let _timing = timing();
    let cancel = CancelToken::new();
    let options = cancellable_options(&cancel);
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
    let _timing = timing();
    let cancel = CancelToken::new();
    let options = cancellable_options(&cancel);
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
    let _timing = timing();
    let cancel = CancelToken::new();
    let options = cancellable_options(&cancel);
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
    let _timing = timing();
    let cancel = CancelToken::new();
    cancel.cancel();
    let options = cancellable_options(&cancel);
    let started = Instant::now();
    let outcome =
        generate_stamp(b"early", UNREACHABLE_COST, 200_000, StampLength::Discovery, &options);
    assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)));
    assert!(started.elapsed() < STOP_WITHIN, "{:?}", started.elapsed());
}

#[test]
fn deadline_stops_a_grind_within_100_ms() {
    let _timing = timing();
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
    let options = GrindOptions::default()
        .with_max_workers(TIMING_WORKERS)
        .with_deadline(Instant::now() + SAFETY_DEADLINE);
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

// A plain test building its own runtime, so the timing guard is not held across an
// await.
#[test]
fn blocking_grind_leaves_a_current_thread_runtime_responsive() {
    let _timing = timing();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("current_thread runtime");
    runtime.block_on(async {
        let cancel = CancelToken::new();
        let options = cancellable_options(&cancel);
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
    });
}
