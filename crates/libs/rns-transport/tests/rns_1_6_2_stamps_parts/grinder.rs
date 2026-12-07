//! The public stamp grinder from outside the crate: cost bounds, randomness, a shared
//! cancel token, past deadlines and pinned-Python acceptance of grinder output
//! (`RNS/Stamps.py:307-326`, `:384-394` @1.6.2).

use std::thread;
use std::time::{Duration, Instant};

use rns_transport::stamp::{
    self, generate_stamp, generate_stamped_key, CancelToken, GrindError, GrindOptions,
    GrindOutcome, StampLength, MAX_COST_FP, STAMP_COST_CAP,
};
use sha2::{Digest, Sha256};

use super::python_verify::{run_python_verify, stamp_record};

const STOP_WITHIN: Duration = Duration::from_millis(100);
const UNREACHABLE_COST: f64 = 60.0;
/// Two workers per grind keep the 100 ms stop checks in this binary from competing with
/// a sibling test that grinds on every core.
const TIMING_WORKERS: usize = 2;
/// Enough workers for the finding tests to stay quick without taking every core.
const FIND_WORKERS: usize = 4;
/// Ends a grind that relies on cancel if the cancel never comes.
const SAFETY_DEADLINE: Duration = Duration::from_secs(10);

fn found<T: std::fmt::Debug>(outcome: Result<GrindOutcome<T>, GrindError>) -> T {
    match outcome {
        Ok(GrindOutcome::Found(found)) => found,
        other => panic!("expected a found result, got {other:?}"),
    }
}

fn cancelled_options() -> GrindOptions {
    let cancel = CancelToken::new();
    cancel.cancel();
    GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(cancel)
}

fn find_options() -> GrindOptions {
    GrindOptions::default().with_max_workers(FIND_WORKERS)
}

fn stamp_valid_at(stamp_bytes: &[u8], cost: f64, material: &[u8], rounds: u32) -> bool {
    stamp::stamp_valid(stamp_bytes, cost, &stamp::stamp_workblock(material, rounds))
}

#[test]
fn cost_bounds_are_inclusive_zero_to_cap() {
    // Pre-cancelled, so a cost-100 grind returns instead of running.
    for cost in [0.0, -0.0, f64::from(STAMP_COST_CAP)] {
        let options = cancelled_options();
        let stamp = generate_stamp(b"bounds", cost, 0, StampLength::Network, &options);
        assert!(matches!(stamp, Ok(GrindOutcome::Cancelled)), "cost {cost}: {stamp:?}");
        let key = generate_stamped_key(b"bounds", cost, &options);
        assert!(matches!(key, Ok(GrindOutcome::Cancelled)), "cost {cost}: {key:?}");
    }
    let above = f64::from_bits(f64::from(STAMP_COST_CAP).to_bits() + 1);
    let below = -f64::MIN_POSITIVE;
    for cost in [above, below, f64::NEG_INFINITY, f64::INFINITY, f64::NAN, f64::MAX] {
        let options = GrindOptions::default().with_max_workers(TIMING_WORKERS);
        assert!(matches!(
            generate_stamp(b"bounds", cost, 0, StampLength::Discovery, &options),
            Err(GrindError::InvalidCost(_))
        ));
        assert!(matches!(
            generate_stamped_key(b"bounds", cost, &options),
            Err(GrindError::InvalidCost(_))
        ));
    }
}

#[test]
fn cost_zero_is_found_immediately_on_both_lengths_and_keys() {
    let options = GrindOptions::default().with_max_workers(1);
    for length in [StampLength::Network, StampLength::Discovery] {
        let started = Instant::now();
        let (stamp, value) = found(generate_stamp(b"", 0.0, 0, length, &options));
        assert_eq!(stamp.len(), length.bytes());
        assert!(stamp_valid_at(&stamp, 0.0, b"", 0));
        assert!(value >= 0.0);
        assert!(started.elapsed() < STOP_WITHIN, "{:?}", started.elapsed());
    }
    let key = found(generate_stamped_key(b"", 0.0, &options));
    assert!(stamp::stamp_valid(key.public_key().as_bytes(), 0.0, b""));
}

#[test]
fn stamps_and_keys_are_random_not_deterministic() {
    let options = find_options();
    let material = Sha256::digest(b"random").to_vec();
    let (a, _) = found(generate_stamp(&material, 8.0, 0, StampLength::Network, &options));
    let (b, _) = found(generate_stamp(&material, 8.0, 0, StampLength::Network, &options));
    assert_ne!(a, b, "two grinds over the same material returned the same stamp");
    let (c, _) = found(generate_stamp(&material, 0.0, 0, StampLength::Discovery, &options));
    let (d, _) = found(generate_stamp(&material, 0.0, 0, StampLength::Discovery, &options));
    assert_ne!(c, d);
    let k1 = found(generate_stamped_key(&material, 4.0, &options));
    let k2 = found(generate_stamped_key(&material, 4.0, &options));
    assert_ne!(k1.public_key().as_bytes(), k2.public_key().as_bytes());
}

#[test]
fn one_token_stops_concurrent_stamp_and_key_grinds_within_100_ms() {
    let cancel = CancelToken::new();
    let options = GrindOptions::default()
        .with_max_workers(TIMING_WORKERS)
        .with_deadline(Instant::now() + SAFETY_DEADLINE)
        .with_cancel(cancel.clone());
    assert_eq!(options.max_workers().get(), TIMING_WORKERS);
    let stamp_options = options.clone();
    let stamp_grind = thread::spawn(move || {
        let outcome =
            generate_stamp(b"shared", UNREACHABLE_COST, 20, StampLength::Discovery, &stamp_options);
        (outcome, Instant::now())
    });
    let key_grind = thread::spawn(move || {
        let outcome = generate_stamped_key(b"shared", UNREACHABLE_COST, &options);
        (outcome, Instant::now())
    });
    thread::sleep(Duration::from_millis(150));
    assert!(!stamp_grind.is_finished() && !key_grind.is_finished());
    let cancelled_at = Instant::now();
    cancel.cancel();
    assert!(cancel.is_cancelled());
    let (stamp, stamp_at) = stamp_grind.join().expect("stamp grind thread");
    let (key, key_at) = key_grind.join().expect("key grind thread");
    assert!(matches!(stamp, Ok(GrindOutcome::Cancelled)), "{stamp:?}");
    assert!(matches!(key, Ok(GrindOutcome::Cancelled)), "{key:?}");
    assert!(stamp_at - cancelled_at < STOP_WITHIN, "{:?}", stamp_at - cancelled_at);
    assert!(key_at - cancelled_at < STOP_WITHIN, "{:?}", key_at - cancelled_at);
}

#[test]
fn past_deadline_expires_promptly_and_future_deadline_still_finds() {
    let past =
        GrindOptions::default().with_max_workers(TIMING_WORKERS).with_deadline(Instant::now());
    let started = Instant::now();
    let stamp = generate_stamp(b"past", UNREACHABLE_COST, 0, StampLength::Network, &past);
    assert!(matches!(stamp, Ok(GrindOutcome::DeadlineExpired)), "{stamp:?}");
    let key = generate_stamped_key(b"past", UNREACHABLE_COST, &past);
    assert!(matches!(key, Ok(GrindOutcome::DeadlineExpired)), "{key:?}");
    assert!(started.elapsed() < STOP_WITHIN, "{:?}", started.elapsed());

    let future = GrindOptions::default()
        .with_max_workers(FIND_WORKERS)
        .with_deadline(Instant::now() + Duration::from_secs(60));
    let (stamp, _) = found(generate_stamp(b"future", 8.0, 0, StampLength::Network, &future));
    assert!(stamp_valid_at(&stamp, 8.0, b"future", 0));
}

#[test]
fn nan_required_cost_fails_closed_for_verification() {
    assert_eq!(stamp::cost_to_fp(f64::NAN), MAX_COST_FP);
    let (stamp_bytes, value) =
        found(generate_stamp(b"nan", 16.0, 0, StampLength::Network, &find_options()));
    assert!(value >= 16.0);
    assert!(stamp::stamp_valid(&stamp_bytes, 16.0, b"nan"));
    assert!(!stamp::stamp_valid(&stamp_bytes, f64::NAN, b"nan"), "NaN cost admitted a stamp");
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; TASK-086 runs it in the hil-pr step"] // TASK-086
fn grinder_output_validates_in_pinned_python() {
    let python_repo = std::env::var("RETICULUM_PY_REPO")
        .expect("set RETICULUM_PY_REPO to the pinned Python Reticulum checkout");
    let options = find_options();
    let net = Sha256::digest(b"grinder-python-net").to_vec();
    let (net_stamp, _) = found(generate_stamp(&net, 16.0, 0, StampLength::Network, &options));
    let disc = Sha256::digest(b"grinder-python-disc").to_vec();
    let (disc_stamp, _) = found(generate_stamp(&disc, 12.0, 20, StampLength::Discovery, &options));
    let keyed = Sha256::digest(b"grinder-python-key").to_vec();
    let key = found(generate_stamped_key(&keyed, 12.5, &options));
    // Python validates a stamped key by passing the public key as the stamp and the
    // material as the workblock (`RNS/Stamps.py:384-389`).
    let records = [
        stamp_record(&net_stamp, &net, 16.0, 0),
        stamp_record(&disc_stamp, &disc, 12.0, 20),
        stamp_record(key.public_key().as_bytes(), &keyed, 12.5, 0),
    ];
    let output =
        run_python_verify(&python_repo, &records, "grinder_output_validates_in_pinned_python");
    assert!(
        output.status.success(),
        "pinned Python rejected grinder output: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
