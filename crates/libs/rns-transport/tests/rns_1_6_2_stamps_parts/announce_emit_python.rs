//! Stamped announces built by a Rust destination, checked by the pinned Python 1.6.2
//! `Identity.validate_announce` with stamps enforced (`RNS/Identity.py:840-931` @1.6.2).

use std::time::{Duration, Instant};

use rand_core::OsRng;
use rns_transport::destination::{DestinationName, SingleInputDestination};
use rns_transport::identity::PrivateIdentity;
use rns_transport::stamp::{
    self, GrindOptions, GrindOutcome, StampLength, DEFAULT_LINK_COST, DESTINATION_VALUE,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::python_verify::{pinned_python_repo, run_python_verify};
use super::{bytes, fixture, timing, FIND_WORKERS};

const APP_DATA: &[u8] = b"rust announce app data";
/// Ends a fresh destination's stamp grind that would otherwise never stop. A debug-build
/// grind at `DESTINATION_VALUE` can take minutes, so the deadline leaves wide headroom.
const GRIND_DEADLINE: Duration = Duration::from_secs(600);

fn announce_record(destination: &mut SingleInputDestination, app_data: Option<&[u8]>) -> Value {
    let packet = destination.announce(OsRng, app_data).expect("stamped announce");
    json!({
        "kind": "announce",
        "hex": hex::encode(packet.to_bytes().expect("announce bytes")),
        "params": {
            "app_data": app_data.map(hex::encode),
            "lr_cost": destination.link_cost(),
        },
    })
}

/// The fixture's `rns16vectors.announce` destination with the stamp Python ground for it.
fn fixture_destination() -> SingleInputDestination {
    let announce = &fixture()["announce"];
    let identity =
        PrivateIdentity::from_private_key_bytes(&bytes(announce, "identity_private_key"))
            .expect("fixture identity");
    let mut destination = SingleInputDestination::new(
        identity,
        DestinationName::new(
            announce["app_name"].as_str().expect("app_name"),
            announce["aspects"][0].as_str().expect("aspect"),
        ),
    );
    let stamp = bytes(announce, "stamp").try_into().expect("14-byte stamp");
    destination.set_stamp(stamp).expect("the fixture stamp is valid");
    destination
}

/// A destination on a fixed key derived from a label, with a stamp ground here at
/// `DESTINATION_VALUE`.
///
/// The key fixes the stamp material, but the grinder starts from random candidates, so
/// how long the grind takes still varies from run to run. The grind holds the
/// [`timing`] lock so it does not slow the grinder's timed stop tests.
fn fresh_destination() -> SingleInputDestination {
    let label = "rns16verify-announce-emit";
    let key =
        [Sha256::digest(format!("{label}-x25519")), Sha256::digest(format!("{label}-ed25519"))]
            .concat();
    let mut destination = SingleInputDestination::new(
        PrivateIdentity::from_private_key_bytes(&key).expect("64-byte key"),
        DestinationName::new("rns16verify", "announce"),
    );
    let _timing = timing();
    let options = GrindOptions::default()
        .with_max_workers(FIND_WORKERS)
        .with_deadline(Instant::now() + GRIND_DEADLINE);
    let outcome = stamp::generate_stamp(
        &destination.stamp_material(),
        DESTINATION_VALUE,
        0,
        StampLength::Network,
        &options,
    );
    let Ok(GrindOutcome::Found((stamp, _))) = outcome else {
        panic!("no announce stamp within {GRIND_DEADLINE:?}: {outcome:?}");
    };
    destination.set_stamp(stamp.try_into().expect("14-byte stamp")).expect("ground stamp is valid");
    destination
}

#[test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn rust_announces_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();

    let mut records = Vec::new();
    for (mut destination, link_cost) in [
        (fixture_destination(), DEFAULT_LINK_COST),
        (fixture_destination(), 7.25),
        (fresh_destination(), 33.0),
    ] {
        destination.set_emit_stamp(true);
        destination.set_link_cost(link_cost).expect("link cost");
        for app_data in [Some(APP_DATA), None] {
            records.push(announce_record(&mut destination, app_data));
        }
    }
    let output =
        run_python_verify(&python_repo, &records, "rust_announces_validate_in_pinned_python");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "pinned Python rejected a Rust announce: {}{}",
        stdout,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains(&format!("verify: {} records accepted", records.len())),
        "Python verified every record: {stdout}"
    );
    assert_eq!(records.len(), 6);
    println!("{}", stdout.trim());

    let mut unstamped = fixture_destination();
    let rejected = run_python_verify(
        &python_repo,
        &[announce_record(&mut unstamped, Some(APP_DATA))],
        "rust_announces_validate_in_pinned_python_rejects",
    );
    assert!(!rejected.status.success(), "enforcing Python accepted an unstamped Rust announce");
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(stderr.contains("rejected"), "Python refused the record itself: {stderr}");
}
