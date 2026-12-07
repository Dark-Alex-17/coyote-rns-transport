//! Consumer usage patterns of the stamp grinder that span more than one grind: a
//! cancel token only stops the grinds holding a clone of it, and one `GrindOptions`
//! value can be reused for back-to-back grinds (`RNS/Stamps.py:307-326`, `:394-423`
//! @1.6.2).

use std::time::Instant;

use rns_transport::stamp::{
    self, generate_stamp, generate_stamped_key, CancelToken, GrindOptions, GrindOutcome,
    StampLength,
};
use sha2::{Digest, Sha256};

use super::{
    find_options, found, timing, SAFETY_DEADLINE, STOP_WITHIN, TIMING_WORKERS, UNREACHABLE_COST,
};

#[test]
fn cancelling_one_token_leaves_an_independent_grind_running() {
    let _timing = timing();
    let doomed = CancelToken::new();
    let doomed_options = GrindOptions::default()
        .with_max_workers(TIMING_WORKERS)
        .with_deadline(Instant::now() + SAFETY_DEADLINE)
        .with_cancel(doomed.clone());
    let survivor = CancelToken::new();
    let survivor_options = GrindOptions::default()
        .with_max_workers(1)
        .with_deadline(Instant::now() + SAFETY_DEADLINE)
        .with_cancel(survivor.clone());

    std::thread::scope(|scope| {
        let doomed_grind = scope.spawn(|| {
            generate_stamp(b"iso-a", UNREACHABLE_COST, 0, StampLength::Network, &doomed_options)
        });
        let survivor_grind =
            scope.spawn(|| generate_stamped_key(b"iso-b", UNREACHABLE_COST, &survivor_options));
        std::thread::sleep(STOP_WITHIN);
        let cancelled_at = Instant::now();
        doomed.cancel();
        let outcome = doomed_grind.join().expect("doomed grind thread");
        assert!(cancelled_at.elapsed() <= STOP_WITHIN, "cancel took {:?}", cancelled_at.elapsed());
        assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)), "{outcome:?}");

        // The other grind holds its own token and must still be running.
        std::thread::sleep(STOP_WITHIN);
        assert!(!survivor.is_cancelled());
        assert!(!survivor_grind.is_finished(), "independent grind stopped with the other token");
        survivor.cancel();
        let outcome = survivor_grind.join().expect("survivor grind thread");
        assert!(matches!(outcome, Ok(GrindOutcome::Cancelled)), "{outcome:?}");
    });
}

#[test]
fn one_options_value_serves_back_to_back_grinds() {
    let options = find_options();
    let material = Sha256::digest(b"probe-reuse").to_vec();
    let (first, _) = found(generate_stamp(&material, 8.0, 0, StampLength::Network, &options));
    let (second, _) = found(generate_stamp(&material, 8.0, 0, StampLength::Network, &options));
    assert!(stamp::stamp_valid(&first, 8.0, &material));
    assert!(stamp::stamp_valid(&second, 8.0, &material));
    let key = found(generate_stamped_key(&material, 8.0, &options));
    assert!(key.value() >= 8.0, "key value {} below cost 8", key.value());
    assert!(!options.cancel().is_cancelled(), "a found grind must not cancel the token");
}
