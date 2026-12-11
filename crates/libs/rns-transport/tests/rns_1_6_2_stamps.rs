use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rns_transport::stamp::{self, GrindError, GrindOptions, GrindOutcome, Target};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "support/accept_within.rs"]
mod accept_within;
#[path = "rns_1_6_2_stamps_parts/announce_emit_python.rs"]
mod announce_emit_python;
#[path = "rns_1_6_2_stamps_parts/announce_emit_python_rebuild.rs"]
mod announce_emit_python_rebuild;
#[path = "rns_1_6_2_stamps_parts/announce_emit_transport.rs"]
mod announce_emit_transport;
#[path = "rns_1_6_2_stamps_parts/announce_emit_usage_probe.rs"]
mod announce_emit_usage_probe;
#[path = "rns_1_6_2_stamps_parts/announce_receive.rs"]
mod announce_receive;
#[path = "rns_1_6_2_stamps_parts/discovery_python_verify.rs"]
mod discovery_python_verify;
#[path = "support/free_loopback_port.rs"]
mod free_loopback_port;
#[path = "rns_1_6_2_stamps_parts/grinder.rs"]
mod grinder;
#[path = "support/learn_announce.rs"]
mod learn_announce;
#[path = "rns_1_6_2_stamps_parts/link_request_python_verify.rs"]
mod link_request_python_verify;
#[path = "support/packets_in.rs"]
mod packets_in;
#[path = "rns_1_6_2_stamps_parts/path_request_ingress.rs"]
mod path_request_ingress;
#[path = "rns_1_6_2_stamps_parts/path_request_usage_probe.rs"]
mod path_request_usage_probe;
#[path = "rns_1_6_2_stamps_parts/policy_default.rs"]
mod policy_default;
#[path = "rns_1_6_2_stamps_parts/policy_invalid_cost.rs"]
mod policy_invalid_cost;
#[path = "rns_1_6_2_stamps_parts/python_verify.rs"]
mod python_verify;
#[path = "support/read_for.rs"]
mod read_for;
#[path = "rns_1_6_2_stamps_parts/resource_request_empty.rs"]
mod resource_request_empty;
#[path = "support/spawn_plain_client.rs"]
mod spawn_plain_client;
#[path = "rns_1_6_2_stamps_parts/usage_probe.rs"]
mod usage_probe;
#[path = "rns_1_6_2_stamps_parts/usage_probe_isolation.rs"]
mod usage_probe_isolation;
#[path = "support/wait_until.rs"]
mod wait_until;

const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
/// The stamp vector count the crate CHANGELOG states.
const STAMP_VECTOR_COUNT: usize = 208;
const NAMED_COSTS: [f64; 8] = [0.0, 12.5, 15.8, 16.0, 23.5, 25.0, 40.0, 100.0];

/// How soon a grind must return once it is cancelled or its deadline passes.
const STOP_WITHIN: Duration = Duration::from_millis(100);
const UNREACHABLE_COST: f64 = 60.0;
/// Workers for a grind whose stop is timed, few enough to leave cores for the test
/// threads doing the timing.
const TIMING_WORKERS: usize = 2;
/// Enough workers for the finding tests to stay quick without taking every core.
const FIND_WORKERS: usize = 4;
/// Ends a grind that would otherwise never stop, so a regression or a failed
/// precondition fails the test instead of hanging it.
const SAFETY_DEADLINE: Duration = Duration::from_secs(30);

/// Serializes the tests that time a grind's stop and the long grinds that would slow
/// them, so none is pushed past `STOP_WITHIN`.
static TIMING: Mutex<()> = Mutex::new(());

/// Holds the timing lock; a test that panicked while holding it does not fail the rest.
fn timing() -> MutexGuard<'static, ()> {
    TIMING.lock().unwrap_or_else(PoisonError::into_inner)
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

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json"))
        .expect("reference fixture")
}

fn bytes(case: &Value, key: &str) -> Vec<u8> {
    hex::decode(case[key].as_str().unwrap_or_else(|| panic!("{key} is a string")))
        .unwrap_or_else(|_| panic!("{key} is hex"))
}

/// The exact IEEE-754 cost Python used; the decimal `cost` field is for readers.
fn cost(case: &Value) -> f64 {
    let bits = case["cost_bits"].as_str().expect("cost_bits");
    f64::from_bits(u64::from_str_radix(bits, 16).expect("cost_bits hex"))
}

fn number(case: &Value, key: &str) -> f64 {
    case[key].as_f64().unwrap_or_else(|| panic!("{key} is a number"))
}

fn target_hex(target: Target) -> String {
    target.to_be_bytes().map_or_else(|| "unbounded".to_string(), hex::encode)
}

#[test]
fn stamp_vectors_match_pinned_python() {
    let fixture = fixture();
    assert_eq!(fixture["reference"], PINNED_RETICULUM);
    assert_eq!(fixture["reference_version"], "1.6.2");
    let vectors = fixture["stamps"].as_array().expect("stamps");
    assert_eq!(vectors.len(), STAMP_VECTOR_COUNT, "stamp vector count");
    for named in NAMED_COSTS {
        assert!(vectors.iter().any(|case| cost(case) == named), "no vector at cost {named}");
    }
    assert!(
        vectors.iter().any(|case| case["valid"] == true && cost(case) >= 20.0),
        "no valid stamp at cost 20 or above"
    );
    for case in vectors {
        let name = &case["name"];
        let rounds = u32::try_from(case["expand_rounds"].as_u64().expect("rounds")).expect("u32");
        let workblock = stamp::stamp_workblock(&bytes(case, "material"), rounds);
        assert_eq!(Some(workblock.len() as u64), case["workblock_len"].as_u64(), "{name}");
        assert_eq!(hex::encode(Sha256::digest(&workblock)), case["workblock_sha256"], "{name}");

        let cost = cost(case);
        let fp = stamp::cost_to_fp(cost);
        assert_eq!(Some(u64::from(fp)), case["cost_fp"].as_u64(), "{name}");
        assert_eq!(hex::encode(stamp::cost_to_bytes(cost)), case["cost_bytes"], "{name}");
        assert_eq!(Some(stamp::quantize_cost(cost)), case["quantized_cost"].as_f64(), "{name}");
        assert_eq!(target_hex(stamp::target_from_cost(cost)), case["target"], "{name}");
        assert_eq!(stamp::target_from_fp(fp), Some(stamp::target_from_cost(cost)), "{name}");

        let stamp_bytes = bytes(case, "stamp");
        assert_eq!(
            Some(stamp::stamp_value(&workblock, &stamp_bytes)),
            case["value"].as_f64(),
            "{name}"
        );
        assert_eq!(
            Some(u64::from(stamp::stamp_value_legacy(&workblock, &stamp_bytes))),
            case["value_legacy"].as_u64(),
            "{name}"
        );
        assert_eq!(
            Some(stamp::stamp_valid(&stamp_bytes, cost, &workblock)),
            case["valid"].as_bool(),
            "{name}"
        );
    }
}

#[test]
fn target_vectors_match_pinned_python() {
    let fixture = fixture();
    let vectors = fixture["targets"].as_array().expect("targets");
    assert!(!vectors.is_empty(), "no target vectors");
    for case in vectors {
        let fp = u16::try_from(case["fp"].as_u64().expect("fp")).expect("u16 fp");
        let target = stamp::target_from_fp(fp).expect("capped fp has a target");
        assert_eq!(target_hex(target), case["target"], "fp {fp}");
        assert_eq!(Some(stamp::cost_from_fp(fp)), case["cost"].as_f64(), "fp {fp}");
        let cost_bytes = stamp::fp_to_bytes(fp);
        assert_eq!(hex::encode(cost_bytes), case["cost_bytes"], "fp {fp}");
        assert_eq!(stamp::fp_from_bytes(cost_bytes), fp, "fp {fp} bytes round trip");
        assert_eq!(Some(stamp::cost_from_bytes(cost_bytes)), case["cost"].as_f64(), "fp {fp}");
    }
}

#[test]
fn vector_groups_for_later_consumers_are_well_formed() {
    let fixture = fixture();

    let announce = &fixture["announce"];
    let material = bytes(announce, "stamp_material");
    assert_eq!(material.len(), 16 + 64 + 10, "announce stamp material length");
    let announce_stamp = bytes(announce, "stamp");
    assert_eq!(announce_stamp.len(), 14, "announce stamp length");
    let (emit_value, required_cost) =
        (number(announce, "emit_value"), number(announce, "required_cost"));
    assert!(
        stamp::stamp_valid(&announce_stamp, emit_value, &material),
        "announce stamp below its emit value {emit_value}"
    );
    assert!(
        stamp::stamp_valid(&announce_stamp, required_cost, &material),
        "announce stamp below its required cost {required_cost}"
    );
    assert_eq!(
        Some(stamp::stamp_value(&material, &announce_stamp)),
        announce["stamp_value"].as_f64(),
        "announce stamp value"
    );
    let ext = bytes(announce, "ext");
    assert_eq!(ext.len(), 18, "announce ext length");
    assert_eq!(ext[..2], [0xc1, 0x00], "announce ext marker and flags");
    assert_eq!(ext[2..16], announce_stamp[..], "announce ext stamp");
    let mut lr_cost_bytes = stamp::cost_to_bytes(number(announce, "lr_cost"));
    lr_cost_bytes.reverse();
    assert_eq!(ext[16..18], lr_cost_bytes, "announce ext carries the link cost low byte first");
    let known = [Value::Bool(true), Value::from("no_stamp"), Value::from("invalid_stamp")];
    let mut verdicts = Vec::new();
    for case in announce["cases"].as_array().expect("announce cases") {
        let name = case["name"].as_str().expect("announce case name");
        let verdict = &case["python_validate_announce"];
        assert!(known.contains(verdict), "{name}: unexpected verdict {verdict}");
        let accepted = *verdict == Value::Bool(true);
        assert_eq!(bytes(case, "data").ends_with(&ext), accepted, "{name}");
        verdicts.push(verdict.clone());
    }
    for verdict in &known {
        assert!(verdicts.contains(verdict), "no announce case with verdict {verdict}");
    }

    let path_request = &fixture["path_request"];
    let forms = path_request["forms"].as_array().expect("path request forms");
    let lengths: Vec<_> = forms.iter().map(|form| bytes(form, "data").len()).collect();
    assert_eq!(lengths, [64, 48, 32], "path request form lengths");
    let pr_stamp = bytes(path_request, "stamp");
    let pr_material = bytes(path_request, "stamp_material");
    for key in ["emit_value", "required_cost"] {
        let cost = number(path_request, key);
        assert!(
            stamp::stamp_valid(&pr_stamp, cost, &pr_material),
            "path request stamp below {key} {cost}"
        );
    }
    assert_eq!(bytes(&forms[0], "data")[48..50], [0xc1, 0x00], "path request ext header");
    assert_eq!(bytes(&forms[0], "data")[50..], pr_stamp[..], "path request ext stamp");

    let link_request = &fixture["link_request"];
    let link_material = bytes(link_request, "stamp_material");
    let link_cost = number(link_request, "cost");
    for case in link_request["cases"].as_array().expect("link request cases") {
        assert_eq!(bytes(case, "request_data").len(), 64, "{}", case["name"]);
        assert_eq!(bytes(case, "request_data_with_mtu").len(), 67, "{}", case["name"]);
        let key = bytes(case, "x25519_public_key");
        assert_eq!(
            Some(stamp::stamp_valid(&key, link_cost, &link_material)),
            case["valid"].as_bool(),
            "{}",
            case["name"]
        );
    }

    assert!(!bytes(&fixture["dstamp"], "file").is_empty(), "empty .dstamp file");
    assert_eq!(
        bytes(&fixture["dstamp"], "stamp"),
        announce_stamp,
        ".dstamp holds the announce stamp"
    );

    for (name, format) in fixture["discovery"]["formats"].as_object().expect("discovery formats") {
        let discovery_stamp = bytes(format, "stamp");
        assert_eq!(discovery_stamp.len(), 32, "{name}");
        let rounds = u32::try_from(format["expand_rounds"].as_u64().expect("rounds")).expect("u32");
        let workblock = stamp::stamp_workblock(&bytes(format, "info_hash"), rounds);
        assert_eq!(
            Some(stamp::stamp_value(&workblock, &discovery_stamp)),
            format["value"].as_f64(),
            "{name}"
        );
    }

    let resource = &fixture["resource_request"];
    let hashmap_is_empty = resource["hashmap_is_empty"].as_u64().expect("hashmap_is_empty");
    let mut expected = vec![u8::try_from(hashmap_is_empty).expect("hashmap_is_empty is a byte")];
    expected.extend(bytes(resource, "resource_hash"));
    assert_eq!(bytes(resource, "request_data"), expected, "resource request data");
}
