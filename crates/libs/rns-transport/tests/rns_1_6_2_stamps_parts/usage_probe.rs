//! Consumer usage patterns of the stamp grinder: the reported value matches
//! `stamp_value`, a ground key is a coherent X25519 keypair, a fractional cost is
//! honoured, a cancelled token stays cancelled, a deadline stops a key grind mid-run,
//! and a grind on `spawn_blocking` under a `current_thread` runtime is cancellable from
//! async code (`RNS/Stamps.py:307-326`, `:394-423` @1.6.2).

use std::time::{Duration, Instant};

use rns_transport::stamp::{
    self, generate_stamp, generate_stamped_key, CancelToken, GrindError, GrindOptions,
    GrindOutcome, StampLength,
};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

const STOP_WITHIN: Duration = Duration::from_millis(100);
const UNREACHABLE_COST: f64 = 60.0;
/// Two workers per grind keep the 100 ms stop checks in this binary from competing with
/// a sibling test that grinds on every core.
const TIMING_WORKERS: usize = 2;
/// Ends a grind that relies on cancel if the cancel never comes, so a failed check
/// cannot leave the runtime drop waiting on it.
const SAFETY_DEADLINE: Duration = Duration::from_secs(10);

fn found<T: std::fmt::Debug>(outcome: Result<GrindOutcome<T>, GrindError>) -> T {
    match outcome {
        Ok(GrindOutcome::Found(found)) => found,
        other => panic!("expected a found result, got {other:?}"),
    }
}

#[test]
fn reported_values_match_stamp_value_and_meet_fractional_cost() {
    let options = GrindOptions::default().with_max_workers(TIMING_WORKERS);
    let material = Sha256::digest(b"probe-fractional").to_vec();
    let (stamp_bytes, value) =
        found(generate_stamp(&material, 12.5, 0, StampLength::Network, &options));
    assert_eq!(stamp_bytes.len(), 14);
    assert_eq!(value, stamp::stamp_value(&material, &stamp_bytes));
    assert!(value >= 12.5, "value {value} below cost 12.5");
    assert!(stamp::stamp_valid(&stamp_bytes, 12.5, &material));

    let (disc, disc_value) =
        found(generate_stamp(&material, 10.0, 20, StampLength::Discovery, &options));
    assert_eq!(disc.len(), 32);
    let workblock = stamp::stamp_workblock(&material, 20);
    assert_eq!(disc_value, stamp::stamp_value(&workblock, &disc));
    assert!(stamp::stamp_valid(&disc, 10.0, &workblock));
}

#[test]
fn ground_key_is_a_coherent_usable_x25519_keypair() {
    let material = Sha256::digest(b"probe-key").to_vec();
    let key = found(generate_stamped_key(
        &material,
        12.5,
        &GrindOptions::default().with_max_workers(TIMING_WORKERS),
    ));
    assert_eq!(PublicKey::from(key.secret()).as_bytes(), key.public_key().as_bytes());
    assert_eq!(key.value(), stamp::stamp_value(&material, key.public_key().as_bytes()));
    assert!(key.value() >= 12.5);
    assert!(stamp::stamp_valid(key.public_key().as_bytes(), 12.5, &material));
    // Usable for ECDH with a peer.
    let peer = StaticSecret::random_from_rng(rand_core::OsRng);
    let ours = key.secret().diffie_hellman(&PublicKey::from(&peer));
    let theirs = peer.diffie_hellman(key.public_key());
    assert_eq!(ours.as_bytes(), theirs.as_bytes());
    // Debug never prints the secret bytes.
    let debug = format!("{key:?}");
    assert!(!debug.contains(&hex::encode(key.secret().to_bytes())), "{debug}");
}

#[test]
fn cancelled_token_stays_cancelled_across_grinds_and_clones() {
    let cancel = CancelToken::new();
    let clone = cancel.clone();
    clone.cancel();
    assert!(cancel.is_cancelled());
    let options = GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(cancel);
    for _ in 0..2 {
        let started = Instant::now();
        let outcome = generate_stamp(b"sticky", 8.0, 0, StampLength::Network, &options);
        assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)), "{outcome:?}");
        assert!(started.elapsed() < STOP_WITHIN);
    }
    // A fresh token is independent.
    let fresh =
        GrindOptions::default().with_max_workers(TIMING_WORKERS).with_cancel(CancelToken::new());
    found(generate_stamp(b"sticky", 4.0, 0, StampLength::Network, &fresh));
}

#[test]
fn deadline_stops_a_running_single_worker_key_grind_promptly() {
    let deadline = Instant::now() + Duration::from_millis(200);
    let options = GrindOptions::default().with_max_workers(1).with_deadline(deadline);
    assert_eq!(options.max_workers().get(), 1);
    let outcome = generate_stamped_key(b"deadline", UNREACHABLE_COST, &options);
    let late = Instant::now().saturating_duration_since(deadline);
    assert!(matches!(outcome, Ok(GrindOutcome::DeadlineExpired)), "{outcome:?}");
    assert!(late < STOP_WITHIN, "returned {late:?} after the deadline");
}

#[test]
fn spawn_blocking_grind_on_current_thread_runtime_is_cancellable_from_async() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("current_thread runtime");
    runtime.block_on(async {
        let cancel = CancelToken::new();
        let options = GrindOptions::default()
            .with_max_workers(TIMING_WORKERS)
            .with_deadline(Instant::now() + SAFETY_DEADLINE)
            .with_cancel(cancel.clone());
        let grind = tokio::task::spawn_blocking(move || {
            generate_stamp(b"async", UNREACHABLE_COST, 0, StampLength::Network, &options)
        });
        let mut ticks = 0_u32;
        let mut interval = tokio::time::interval(Duration::from_millis(10));
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(200) {
            interval.tick().await;
            ticks += 1;
        }
        assert!(ticks >= 15, "runtime starved: {ticks} ticks in 200 ms");
        assert!(!grind.is_finished());
        let cancelled_at = Instant::now();
        cancel.cancel();
        let outcome = tokio::time::timeout(STOP_WITHIN, grind)
            .await
            .expect("grind did not stop within 100 ms of cancel")
            .expect("grind task");
        assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)), "{outcome:?}");
        assert!(cancelled_at.elapsed() < STOP_WITHIN);
    });
}
