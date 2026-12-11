use rns_transport::discovery::announce::{
    encode_plain_announce, DiscoverableInterface, DEFAULT_STAMP_VALUE, STAMP_SIZE,
    WORKBLOCK_EXPAND_ROUNDS, WORKBLOCK_EXPAND_ROUNDS_LEGACY,
};
use rns_transport::stamp::{self, GrindOutcome, StampLength};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::python_verify::{pinned_python_repo, run_python_verify};
use super::{find_options, found};

fn interface(interface_type: &str, transport_id: u8) -> DiscoverableInterface {
    DiscoverableInterface {
        interface_type: interface_type.to_string(),
        transport: true,
        transport_id: [transport_id; 16],
        name: format!("rust {interface_type}"),
        latitude: Some(44.5),
        longitude: Some(-63.5),
        height: None,
        operator_lxmf_address: None,
        reachable_on: Some("relay.example".to_string()),
        port: Some(4242),
        ifac_netname: None,
        ifac_netkey: None,
        frequency: None,
        bandwidth: None,
        spreading_factor: None,
        coding_rate: None,
        modulation: None,
        channel: None,
        destination_cost: 23.5,
        pr_cost: 15.8,
    }
}

fn rnode() -> DiscoverableInterface {
    DiscoverableInterface {
        reachable_on: None,
        port: None,
        frequency: Some(868_000_000),
        bandwidth: Some(125_000),
        spreading_factor: Some(8),
        coding_rate: Some(5),
        ..interface("RNodeInterface", 0x33)
    }
}

fn encoded(interface: &DiscoverableInterface) -> Vec<u8> {
    match encode_plain_announce(interface, DEFAULT_STAMP_VALUE, &find_options()) {
        Ok(GrindOutcome::Found(payload)) => payload,
        other => panic!("{} announce did not encode: {other:?}", interface.interface_type),
    }
}

/// The value of `payload`'s stamp over the workblock of `expand_rounds`.
fn stamp_value(payload: &[u8], expand_rounds: u32) -> f64 {
    let (packed, stamp) = payload[1..].split_at(payload.len() - 1 - STAMP_SIZE);
    stamp::stamp_value(&stamp::stamp_workblock(&Sha256::digest(packed), expand_rounds), stamp)
}

fn discovery_record(payload: &[u8], interface: &DiscoverableInterface, value: f64) -> Value {
    json!({
        "kind": "discovery",
        "hex": hex::encode(payload),
        "params": {
            "required_value": DEFAULT_STAMP_VALUE,
            "value": value,
            "name": interface.name,
            "transport_id": hex::encode(interface.transport_id),
            "dst_cost": stamp::quantize_cost(interface.destination_cost),
            "pr_cost": stamp::quantize_cost(interface.pr_cost),
        },
    })
}

/// `payload` with its stamp ground again over the 20-round workblock announcers before
/// RNS 1.6.2 used, and not valid over the unexpanded one.
fn legacy_stamped(payload: &[u8]) -> Vec<u8> {
    let packed = &payload[1..payload.len() - STAMP_SIZE];
    let info_hash = Sha256::digest(packed);
    let unexpanded = stamp::stamp_workblock(&info_hash, WORKBLOCK_EXPAND_ROUNDS);
    let legacy = std::iter::repeat_with(|| {
        found(stamp::generate_stamp(
            &info_hash,
            DEFAULT_STAMP_VALUE,
            WORKBLOCK_EXPAND_ROUNDS_LEGACY,
            StampLength::Discovery,
            &find_options(),
        ))
        .0
    })
    .find(|legacy| !stamp::stamp_valid(legacy, DEFAULT_STAMP_VALUE, &unexpanded))
    .expect("an endless search ends only with a find");
    [&payload[..1], packed, &legacy].concat()
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn rust_discovery_announces_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();
    let interfaces =
        [interface("BackboneInterface", 0x11), interface("TCPServerInterface", 0x22), rnode()];
    let payloads: Vec<_> = interfaces.iter().map(encoded).collect();
    let records: Vec<_> = interfaces
        .iter()
        .zip(&payloads)
        .map(|(interface, payload)| {
            discovery_record(payload, interface, stamp_value(payload, WORKBLOCK_EXPAND_ROUNDS))
        })
        .collect();
    let output = run_python_verify(
        &python_repo,
        &records,
        "rust_discovery_announces_validate_in_pinned_python",
    );
    assert!(
        output.status.success(),
        "pinned Python rejected a Rust discovery announce: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout).trim());

    let misvalued = discovery_record(
        &payloads[0],
        &interfaces[0],
        stamp_value(&payloads[0], WORKBLOCK_EXPAND_ROUNDS) + 1.0,
    );
    let rejected = run_python_verify(
        &python_repo,
        &[misvalued],
        "rust_discovery_announces_validate_in_pinned_python_misvalued",
    );
    assert!(!rejected.status.success(), "the verifier accepted a record with the wrong value");

    let legacy = legacy_stamped(&payloads[0]);
    let legacy_value = stamp_value(&legacy, WORKBLOCK_EXPAND_ROUNDS_LEGACY);
    let rejected = run_python_verify(
        &python_repo,
        &[discovery_record(&legacy, &interfaces[0], legacy_value)],
        "rust_discovery_announces_validate_in_pinned_python_rejects",
    );
    assert!(!rejected.status.success(), "the verifier accepted a 20-round discovery stamp");
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(stderr.contains("rejected"), "Python refused the record itself: {stderr}");
}
