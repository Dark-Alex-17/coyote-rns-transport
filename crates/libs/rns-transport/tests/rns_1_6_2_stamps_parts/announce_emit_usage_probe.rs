//! The destination-side announce emit surface driven from outside the crate, with
//! expectations computed from the RNS 1.6.2 wire layout rather than from the crate's
//! own constants.
//!
//! - a cold destination emits unstamped (0.18.5 layout), announces link cost 12.5 and
//!   holds no stamp;
//! - emit on without a stamp fails every constructor with `StampUnavailable`, and a
//!   refused `set_stamp` keeps the stamp held before;
//! - the stamp material is `dest_hash(16) || public_key(64) || name_hash(10)` as read
//!   back from the announce bytes, and a set stamp reaches `DESTINATION_VALUE` there;
//! - a stamped announce ends with `C1 00 stamp(14) frac int`, is reusable across
//!   announces, and turning emit back off restores the unstamped layout;
//! - the HEADER_1 `len(raw) + 16 <= 500` boundary computed from the wire layout
//!   (unstamped, stamped, ratchet);
//! - (ignored, pinned Python) path responses, ratchet announces, clamped link costs and
//!   the largest stamped announce all pass enforcing `Identity.validate_announce`.

use rand_core::OsRng;
use rns_transport::destination::{DestinationAnnounce, DestinationName, SingleInputDestination};
use rns_transport::error::RnsError;
use rns_transport::identity::PrivateIdentity;
use rns_transport::packet::Packet;
use rns_transport::stamp::{self, DEFAULT_LINK_COST, DESTINATION_VALUE};
use serde_json::{json, Value};

use super::python_verify::{pinned_python_repo, run_python_verify};
use super::{bytes, fixture};

/// public key(64) + name hash(10) + random hash(10) + signature(64).
const ANNOUNCE_FIXED: usize = 64 + 10 + 10 + 64;
/// flags + hops + destination hash + context of a HEADER_1 packet.
const HEADER_1: usize = 2 + 16 + 1;
const MTU: usize = 500;
const TRANSPORT_ID: usize = 16;
const EXT: usize = 18;
const RATCHET: usize = 32;
/// The largest unstamped app data a HEADER_1 announce without a ratchet can carry.
const MAX_PLAIN_APP_DATA: usize = MTU - TRANSPORT_ID - HEADER_1 - ANNOUNCE_FIXED;

fn fixture_destination() -> SingleInputDestination {
    let announce = &fixture()["announce"];
    let identity =
        PrivateIdentity::from_private_key_bytes(&bytes(announce, "identity_private_key"))
            .expect("fixture identity");
    SingleInputDestination::new(
        identity,
        DestinationName::new(
            announce["app_name"].as_str().expect("app_name"),
            announce["aspects"][0].as_str().expect("aspect"),
        ),
    )
}

fn fixture_stamp() -> [u8; 14] {
    bytes(&fixture()["announce"], "stamp").try_into().expect("14-byte stamp")
}

fn stamped_destination() -> SingleInputDestination {
    let mut destination = fixture_destination();
    destination.set_stamp(fixture_stamp()).expect("fixture stamp is valid");
    destination.set_emit_stamp(true);
    destination
}

fn data(packet: &Packet) -> &[u8] {
    packet.data.as_slice()
}

fn too_large(result: Result<Packet, RnsError>, size: usize) -> bool {
    matches!(result, Err(RnsError::AnnounceTooLarge { size: s, max, .. }) if s == size && max == MTU)
}

#[test]
fn cold_destination_defaults_follow_the_spec() {
    let destination = fixture_destination();
    assert!(!destination.emit_stamp(), "emit_stamp defaults off");
    assert_eq!(destination.link_cost(), 12.5);
    assert_eq!(DEFAULT_LINK_COST, 12.5);
    assert_eq!(destination.target_value(), 25.0);
    assert!(destination.stamp().is_none());
}

#[test]
fn emit_off_keeps_the_0_18_5_layout_and_validates_unstamped() {
    let mut destination = fixture_destination();
    // A held stamp must not leak into announces while emit is off.
    destination.set_stamp(fixture_stamp()).expect("stamp");
    for app_data in [Some(&b"plain"[..]), Some(&[0xC1_u8; 18][..]), None] {
        let packet = destination.announce(OsRng, app_data).expect("announce");
        let expected = app_data.unwrap_or_default();
        assert_eq!(data(&packet).len(), ANNOUNCE_FIXED + expected.len());
        assert_eq!(&data(&packet)[ANNOUNCE_FIXED..], expected);
        let info = DestinationAnnounce::validate_with_cost(&packet, Some(0.0)).expect("valid");
        assert_eq!(info.link_cost, None);
    }
}

#[test]
fn emit_on_without_a_stamp_is_unavailable_everywhere() {
    let mut destination = fixture_destination();
    destination.set_emit_stamp(true);
    assert!(matches!(destination.announce(OsRng, None), Err(RnsError::StampUnavailable)));
    assert!(matches!(
        destination.announce_with_context(OsRng, Some(b"x"), false),
        Err(RnsError::StampUnavailable)
    ));
    assert!(matches!(destination.path_response(OsRng, None), Err(RnsError::StampUnavailable)));
    assert!(matches!(
        destination.path_response_with_tag(OsRng, None, Some(b"fresh-tag")),
        Err(RnsError::StampUnavailable)
    ));
    // Recovers once a stamp is set; no sticky failure state.
    destination.set_stamp(fixture_stamp()).expect("stamp");
    destination.announce(OsRng, None).expect("announce after stamp");
}

#[test]
fn refused_stamp_keeps_the_previous_one() {
    let mut destination = fixture_destination();
    let mut bad = fixture_stamp();
    bad[0] ^= 0xFF;
    assert!(
        stamp::stamp_value(&destination.stamp_material(), &bad) < DESTINATION_VALUE,
        "the flipped fixture stamp must be below the target value"
    );
    assert!(matches!(destination.set_stamp(bad), Err(RnsError::InvalidStamp)));
    assert!(destination.stamp().is_none());
    destination.set_stamp(fixture_stamp()).expect("good");
    assert!(matches!(destination.set_stamp(bad), Err(RnsError::InvalidStamp)));
    assert_eq!(destination.stamp(), Some(&fixture_stamp()));
    assert!(matches!(destination.set_stamp([0; 14]), Err(RnsError::InvalidStamp)));
}

#[test]
fn stamp_material_is_read_back_from_the_announce() {
    let mut destination = fixture_destination();
    let packet = destination.announce(OsRng, None).expect("announce");
    let d = data(&packet);
    let material = [packet.destination.as_slice(), &d[..64], &d[64..74]].concat();
    assert_eq!(material.len(), 90);
    assert_eq!(destination.stamp_material(), material);
    assert!(stamp::stamp_valid(&fixture_stamp(), DESTINATION_VALUE, &material));
}

#[test]
fn stamped_announce_ends_with_the_ext_block_and_round_trips() {
    let mut destination = stamped_destination();
    for (link_cost, frac_int) in [(12.5, [0x80, 0x0C]), (40.0, [0x00, 0x28]), (0.0, [0, 0])] {
        destination.set_link_cost(link_cost).expect("link cost");
        // One stamp serves many announces.
        for _ in 0..3 {
            let app_data = b"lxmf app data";
            let packet = destination.announce(OsRng, Some(app_data)).expect("announce");
            let d = data(&packet);
            assert_eq!(d.len(), ANNOUNCE_FIXED + app_data.len() + EXT);
            let tail = &d[d.len() - EXT..];
            assert_eq!(tail[0], 0xC1);
            assert_eq!(tail[1], 0x00);
            assert_eq!(&tail[2..16], &fixture_stamp());
            assert_eq!(&tail[16..], &frac_int, "frac byte then int byte for {link_cost}");
            let info = DestinationAnnounce::validate(&packet).expect("valid");
            assert_eq!(info.app_data, app_data);
            assert_eq!(info.link_cost, Some(link_cost));
            assert!(info.stamp_value.expect("stamp value") >= DESTINATION_VALUE);
        }
    }
    // Empty app data strips back to empty.
    let packet = destination.announce(OsRng, None).expect("announce");
    assert_eq!(data(&packet).len(), ANNOUNCE_FIXED + EXT);
    assert!(DestinationAnnounce::validate(&packet).expect("valid").app_data.is_empty());

    destination.set_emit_stamp(false);
    let packet = destination.announce(OsRng, Some(b"off")).expect("announce");
    assert_eq!(&data(&packet)[ANNOUNCE_FIXED..], b"off");
}

#[test]
fn link_cost_clamps_and_rejects_nan() {
    let mut destination = fixture_destination();
    destination.set_link_cost(55.0).expect("clamped");
    assert_eq!(destination.link_cost(), 40.0);
    destination.set_link_cost(-3.0).expect("clamped");
    assert_eq!(destination.link_cost(), 0.0);
    destination.set_link_cost(7.25).expect("set");
    assert_eq!(destination.link_cost(), 7.25);
    assert!(matches!(destination.set_link_cost(f64::NAN), Err(RnsError::InvalidArgument)));
    assert_eq!(destination.link_cost(), 7.25);
    destination.set_link_cost(f64::INFINITY).expect("clamped");
    assert_eq!(destination.link_cost(), 40.0);
}

#[test]
fn size_guard_matches_the_wire_math() {
    let mut destination = fixture_destination();
    let fits = vec![0x5A; MAX_PLAIN_APP_DATA];
    let over = vec![0x5A; MAX_PLAIN_APP_DATA + 1];
    let packet = destination.announce(OsRng, Some(&fits)).expect("largest fits");
    assert_eq!(packet.to_bytes().expect("bytes").len() + TRANSPORT_ID, MTU);
    assert!(too_large(destination.announce(OsRng, Some(&over)), MTU + 1));

    let mut stamped = stamped_destination();
    let fits = vec![0x5A; MAX_PLAIN_APP_DATA - EXT];
    let over = vec![0x5A; MAX_PLAIN_APP_DATA - EXT + 1];
    let packet = stamped.announce(OsRng, Some(&fits)).expect("largest stamped fits");
    assert_eq!(packet.to_bytes().expect("bytes").len() + TRANSPORT_ID, MTU);
    assert!(too_large(stamped.announce(OsRng, Some(&over)), MTU + 1));
    assert!(too_large(stamped.path_response_with_tag(OsRng, Some(&over), Some(b"t")), MTU + 1));
    // A refused announce does not poison the next one.
    stamped.announce(OsRng, Some(b"small")).expect("small announce after refusal");

    let temp = tempfile::TempDir::new().expect("temp");
    stamped.enable_ratchets(temp.path().join("r")).expect("ratchets");
    let fits = vec![0x5A; MAX_PLAIN_APP_DATA - EXT - RATCHET];
    let over = vec![0x5A; MAX_PLAIN_APP_DATA - EXT - RATCHET + 1];
    let packet = stamped.announce(OsRng, Some(&fits)).expect("largest stamped ratchet fits");
    assert_eq!(packet.to_bytes().expect("bytes").len() + TRANSPORT_ID, MTU);
    assert!(too_large(stamped.announce(OsRng, Some(&over)), MTU + 1));
}

fn record(packet: &Packet, app_data: Option<&[u8]>, lr_cost: f64) -> Value {
    json!({
        "kind": "announce",
        "hex": hex::encode(packet.to_bytes().expect("announce bytes")),
        // Python records the cost decoded from the frac/int bytes, i.e. quantized.
        "params": {"app_data": app_data.map(hex::encode), "lr_cost": stamp::quantize_cost(lr_cost)},
    })
}

#[test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn usage_probe_announce_shapes_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();
    let mut records = Vec::new();
    let mut destination = stamped_destination();

    for (requested, announced) in [(55.0, 40.0), (-1.0, 0.0), (0.0, 0.0), (15.8, 15.80078125)] {
        destination.set_link_cost(requested).expect("link cost");
        assert_eq!(destination.link_cost(), announced);
        let packet = destination.announce(OsRng, Some(b"clamped")).expect("announce");
        records.push(record(&packet, Some(b"clamped"), announced));
    }
    destination.set_link_cost(DEFAULT_LINK_COST).expect("link cost");

    let packet = destination
        .path_response_with_tag(OsRng, Some(b"pr"), Some(b"tag-1"))
        .expect("path response");
    records.push(record(&packet, Some(b"pr"), 12.5));

    let largest = vec![0x5A; MAX_PLAIN_APP_DATA - EXT];
    let packet = destination.announce(OsRng, Some(&largest)).expect("largest");
    records.push(record(&packet, Some(&largest), 12.5));

    // App data that itself looks like an ext block must survive the strip.
    let lookalike = [0xC1_u8; EXT];
    let packet = destination.announce(OsRng, Some(&lookalike)).expect("lookalike");
    records.push(record(&packet, Some(&lookalike), 12.5));

    let temp = tempfile::TempDir::new().expect("temp");
    destination.enable_ratchets(temp.path().join("r")).expect("ratchets");
    let packet = destination.announce(OsRng, Some(b"ratchet")).expect("ratchet announce");
    records.push(record(&packet, Some(b"ratchet"), 12.5));

    let output = run_python_verify(&python_repo, &records, "usage_probe_announce_shapes");
    assert!(
        output.status.success(),
        "pinned Python rejected a Rust announce: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout).trim());
}
