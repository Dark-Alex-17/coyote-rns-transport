//! Live announces from the public `SingleInputDestination` API, rebuilt byte for byte by
//! the pinned Python 1.6.2 `Destination._announce` from the same identity, random bytes
//! and timebase (`RNS/Destination.py:323-397` @1.6.2).
//!
//! Emit off must equal Python with `STAMP_DESTINATIONS` off (the 0.18.5 layout); emit on
//! must equal Python with the same stamp and link cost, including clamped and quantized
//! costs and path responses (`context = PATH_RESPONSE`).

use std::path::Path;
use std::process::Command;

use rand_core::OsRng;
use rns_transport::destination::{DestinationName, SingleInputDestination};
use rns_transport::identity::PrivateIdentity;
use rns_transport::packet::Packet;
use serde_json::{json, Value};

use super::python_verify::pinned_python_repo;
use super::{bytes, fixture};

const APP_NAME: &str = "rns16vectors";
const ASPECT: &str = "announce";

fn destination() -> SingleInputDestination {
    let announce = &fixture()["announce"];
    let identity =
        PrivateIdentity::from_private_key_bytes(&bytes(announce, "identity_private_key"))
            .expect("fixture identity");
    SingleInputDestination::new(identity, DestinationName::new(APP_NAME, ASPECT))
}

fn fixture_stamp() -> [u8; 14] {
    bytes(&fixture()["announce"], "stamp").try_into().expect("14-byte stamp")
}

struct Shape<'a> {
    name: &'a str,
    stamp: Option<[u8; 14]>,
    link_cost: f64,
    app_data: Option<&'a [u8]>,
    tag: Option<&'a [u8]>,
}

fn emit(shape: &Shape<'_>) -> Value {
    let mut destination = destination();
    if let Some(stamp) = shape.stamp {
        destination.set_stamp(stamp).expect("fixture stamp");
        destination.set_emit_stamp(true);
    }
    destination.set_link_cost(shape.link_cost).expect("link cost");
    let packet: Packet = match shape.tag {
        Some(tag) => destination.path_response_with_tag(OsRng, shape.app_data, Some(tag)),
        None => destination.announce(OsRng, shape.app_data),
    }
    .expect("announce");
    json!({
        "name": shape.name,
        "raw": hex::encode(packet.to_bytes().expect("announce bytes")),
        "identity_private_key": fixture()["announce"]["identity_private_key"],
        "app_name": APP_NAME,
        "aspect": ASPECT,
        "app_data": shape.app_data.map(hex::encode),
        "stamp": shape.stamp.map(hex::encode),
        // Python clamps the requested cost itself (`RNS/Destination.py:420`).
        "link_cost": shape.link_cost,
        "path_response": shape.tag.is_some(),
        "tag": shape.tag.map(hex::encode),
    })
}

#[test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn live_announces_equal_python_1_6_2_rebuilds() {
    let python_repo = pinned_python_repo();
    let stamp = Some(fixture_stamp());
    let lookalike = [0xC1_u8; 18];
    let shapes = [
        Shape {
            name: "off-app-data",
            stamp: None,
            link_cost: 12.5,
            app_data: Some(b"plain"),
            tag: None,
        },
        Shape { name: "off-no-app-data", stamp: None, link_cost: 12.5, app_data: None, tag: None },
        Shape {
            name: "off-lookalike",
            stamp: None,
            link_cost: 12.5,
            app_data: Some(&lookalike),
            tag: None,
        },
        Shape {
            name: "off-path-response",
            stamp: None,
            link_cost: 12.5,
            app_data: Some(b"pr"),
            tag: Some(b"tag-off"),
        },
        Shape {
            name: "on-default-cost",
            stamp,
            link_cost: 12.5,
            app_data: Some(b"lxmf app data"),
            tag: None,
        },
        Shape { name: "on-no-app-data", stamp, link_cost: 12.5, app_data: None, tag: None },
        Shape {
            name: "on-quantized-cost",
            stamp,
            link_cost: 15.8,
            app_data: Some(b"q"),
            tag: None,
        },
        Shape { name: "on-clamped-high", stamp, link_cost: 55.0, app_data: Some(b"hi"), tag: None },
        Shape { name: "on-clamped-low", stamp, link_cost: -2.0, app_data: Some(b"lo"), tag: None },
        Shape {
            name: "on-path-response",
            stamp,
            link_cost: 7.25,
            app_data: Some(b"pr"),
            tag: Some(b"tag-on"),
        },
    ];
    let records: Vec<Value> = shapes.iter().map(emit).collect();

    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/rns16-verify");
    std::fs::create_dir_all(&dir).expect("verify dir");
    let path = dir.join(format!("python_rebuild-{}.json", std::process::id()));
    std::fs::write(&path, serde_json::to_vec_pretty(&records).expect("json")).expect("records");
    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    let output = Command::new(python)
        .arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/rns_1_6_2_stamps_parts/python_rebuild_announce.py"),
        )
        .arg("--reference")
        .arg(&python_repo)
        .arg(&path)
        .env("PYTHONPATH", &python_repo)
        .output()
        .expect("run the Python rebuild");
    let _ = std::fs::remove_file(&path);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "a Rust announce differs from Python 1.6.2: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains(&format!("rebuild: {} records", records.len())), "{stdout}");
    println!("{}", stdout.trim());
}
