//! Spec-first usage probe for `rns_transport::stamp`.
//!
//! Expectations come from `RNS/Stamps.py` @1.6.2 (`:91-104`, `:176-276`, `:915-952`), not
//! from the Rust implementation. The offline tests pin edge behaviour the spec states
//! directly; the ignored test feeds fresh edge inputs (none taken from the committed
//! fixture) to both the Rust port and the pinned Python module and requires equality.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use rns_transport::stamp::{self, Target};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
/// Python Reticulum's `STAMP_COST_CAP` (`RNS/Transport.py:198`): its target is the single bit
/// `2^(256-100)`, byte 12 of the big-endian bound.
const CAP_TARGET_BYTE: (usize, u8) = (12, 0x10);

/// Costs at rounding and clamp boundaries of `floor(cost * 256 + 0.5)` clamped to `0..=25600`.
const EDGE_COSTS: [f64; 22] = [
    -1.0,
    -0.0,
    0.0,
    0.001_953_124_999_999_999_8, // just below 1/512: rounds to fp 0
    0.001_953_125,               // exactly 1/512: rounds up to fp 1
    0.005_859_375,               // 3/512: half step rounds up to fp 2
    0.5,
    1.0,
    7.998_046_875, // 2047.5/256: half step rounds up
    12.5,
    13.0,
    15.8,
    16.0,
    23.5,
    25.0,
    40.0,
    99.998_046_875,
    99.999,
    100.0,
    100.001,
    255.996,
    1.0e12,
];

fn target_hex(target: Target) -> String {
    target.to_be_bytes().map_or_else(|| "unbounded".to_string(), hex::encode)
}

#[test]
fn cost_zero_admits_every_stamp_and_has_unbounded_target() {
    // `target_from_fp(0)` is `2^256` (`RNS/Stamps.py:937-949`), above every product.
    assert_eq!(stamp::target_from_fp(0), Some(Target::Unbounded));
    assert_eq!(stamp::target_from_cost(0.0), Target::Unbounded);
    for candidate in [&b""[..], b"\x00", b"any stamp at all"] {
        assert!(stamp::stamp_valid(candidate, 0.0, b""));
        assert!(stamp::stamp_valid(candidate, -5.0, b"material"));
    }
}

#[test]
fn costs_clamp_to_zero_and_the_cap() {
    assert_eq!(stamp::cost_to_fp(-3.0), 0);
    assert_eq!(stamp::cost_to_fp(100.0), 25_600);
    assert_eq!(stamp::cost_to_fp(250.0), 25_600);
    assert_eq!(stamp::cost_to_bytes(250.0), [0x64, 0x00]);
    assert_eq!(stamp::quantize_cost(15.8), 4045.0 / 256.0);
    let mut cap_target = [0_u8; 32];
    cap_target[CAP_TARGET_BYTE.0] = CAP_TARGET_BYTE.1;
    assert_eq!(stamp::target_from_cost(100.0), Target::Bounded(cap_target));
    assert_eq!(stamp::target_from_cost(1000.0), Target::Bounded(cap_target));
}

#[test]
fn peer_cost_bytes_beyond_the_cap_never_panic() {
    // `fp_from_bytes` accepts any two bytes; Python asserts in `target_from_fp` above the cap.
    for bytes in [[0x64, 0x01], [0xff, 0xff], [0x80, 0x00]] {
        let fp = stamp::fp_from_bytes(bytes);
        assert_eq!(stamp::fp_to_bytes(fp), bytes);
        assert_eq!(stamp::target_from_fp(fp), None);
        let _ = stamp::cost_from_bytes(bytes);
    }
    assert!(stamp::target_from_fp(25_600).is_some());
}

#[test]
fn workblock_rounds_zero_is_material_and_rounds_expand_by_256() {
    assert_eq!(stamp::stamp_workblock(b"material", 0), b"material".to_vec());
    assert_eq!(stamp::stamp_workblock(b"", 0), Vec::<u8>::new());
    assert_eq!(stamp::stamp_workblock(b"material", 1).len(), 256);
    assert_eq!(stamp::stamp_workblock(b"material", 3).len(), 768);
    let three = stamp::stamp_workblock(b"material", 3);
    assert_eq!(three[..256], stamp::stamp_workblock(b"material", 1)[..]);
}

/// Inputs fed to both sides: (material, stamp, expand_rounds, cost).
fn stamp_inputs() -> Vec<(Vec<u8>, Vec<u8>, u32, f64)> {
    let mut inputs = vec![
        (Vec::new(), Vec::new(), 0, 0.0),
        (Vec::new(), b"x".to_vec(), 0, 1.0),
        (Vec::new(), b"x".to_vec(), 2, 1.0),
        (b"m".to_vec(), Vec::new(), 1, 2.0),
        (b"probe".to_vec(), vec![0xff; 32], 20, 0.5),
        (b"probe".to_vec(), vec![0x00; 14], 2, 300.0),
    ];
    // Search low-cost stamps, then probe each at its exact value and one grid step above.
    let search_cost = 9.0_f64;
    // `1 << (ceil(cost) + 6)` candidates: at least 64 expected hits, so a miss is a bug.
    let limit = 1_usize
        .checked_shl(search_cost.ceil() as u32 + 6)
        .unwrap_or_else(|| panic!("cost {search_cost} is too high for a counter search"));
    for (index, rounds) in [0_u32, 0, 0, 1, 5, 20].into_iter().enumerate() {
        let material = Sha256::digest(format!("probe-material-{index}")).to_vec();
        let workblock = stamp::stamp_workblock(&material, rounds);
        let found = (0_u64..)
            .take(limit)
            .map(|counter| counter.to_be_bytes().to_vec())
            .find(|candidate| stamp::stamp_value(&workblock, candidate) >= search_cost)
            .unwrap_or_else(|| panic!("no stamp at cost {search_cost} within {limit} candidates"));
        let value = stamp::stamp_value(&workblock, &found);
        for cost in [value, value + 1.0 / 256.0, value - 1.0 / 256.0, value.floor(), value.ceil()] {
            inputs.push((material.clone(), found.clone(), rounds, cost));
        }
    }
    for (index, cost) in EDGE_COSTS.iter().enumerate() {
        let material = Sha256::digest(format!("probe-edge-{index}")).to_vec();
        inputs.push((material, (index as u64).to_be_bytes().to_vec(), 0, *cost));
    }
    inputs
}

const PYTHON_ORACLE: &str = r#"
import json, os, struct, sys
import RNS
import RNS.Stamps as S
RNS.loglevel = RNS.LOG_NONE
req = json.load(sys.stdin)
def cost(bits): return struct.unpack(">d", bytes.fromhex(bits))[0]
def thex(t): return "unbounded" if t >= 1 << 256 else t.to_bytes(32, "big").hex()
out = {"version": RNS.__version__, "file": os.path.realpath(RNS.__file__),
       "costs": [], "stamps": [], "targets": []}
for bits in req["costs"]:
    c = cost(bits); fp = S.cost_to_fp(c)
    out["costs"].append({"fp": fp, "bytes": S.cost_to_bytes(c).hex(),
                         "quantized": S.quantize_cost(c), "target": thex(S.target_from_cost(c))})
for fp in req["fps"]:
    out["targets"].append({"target": thex(S.target_from_fp(fp)), "bytes": S.fp_to_bytes(fp).hex(),
                           "cost": S.cost_from_fp(fp)})
for r in req["stamps"]:
    m = bytes.fromhex(r["material"]); st = bytes.fromhex(r["stamp"])
    wb = S.stamp_workblock(m, expand_rounds=r["rounds"])
    out["stamps"].append({"wb_sha": __import__("hashlib").sha256(wb).hexdigest(),
                          "value": S.stamp_value(wb, st), "legacy": S.stamp_value_legacy(wb, st),
                          "valid": S.stamp_valid(st, cost(r["cost"]), wb)})
json.dump(out, sys.stdout)
"#;

fn bits(cost: f64) -> String {
    format!("{:016x}", cost.to_bits())
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn fresh_edge_inputs_match_pinned_python() {
    let python_repo = std::env::var("RETICULUM_PY_REPO").expect("set RETICULUM_PY_REPO");
    let revision = Command::new("git")
        .args(["-C", &python_repo, "rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {python_repo}");
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED_RETICULUM);

    let stamps = stamp_inputs();
    let fps: Vec<u16> = vec![0, 1, 2, 127, 128, 255, 256, 257, 3199, 4045, 6400, 25_599, 25_600];
    let request = json!({
        "costs": EDGE_COSTS.iter().map(|c| bits(*c)).collect::<Vec<_>>(),
        "fps": fps,
        "stamps": stamps.iter().map(|(m, s, r, c)| json!({
            "material": hex::encode(m), "stamp": hex::encode(s), "rounds": r, "cost": bits(*c),
        })).collect::<Vec<_>>(),
    });
    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    let mut child = Command::new(python)
        .args(["-c", PYTHON_ORACLE])
        .env("PYTHONPATH", &python_repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn the pinned Python oracle");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(request.to_string().as_bytes())
        .expect("write oracle request");
    let output = child.wait_with_output().expect("oracle output");
    assert!(output.status.success(), "oracle failed: {}", String::from_utf8_lossy(&output.stderr));
    let reply: Value = serde_json::from_slice(&output.stdout).expect("oracle json");
    assert_eq!(reply["version"], "1.6.2");
    let imported = Path::new(reply["file"].as_str().expect("RNS.__file__"));
    let expected_package = Path::new(&python_repo).join("RNS").canonicalize().expect("RNS package");
    assert_eq!(imported.parent(), Some(expected_package.as_path()), "RNS imported from elsewhere");

    let costs = reply["costs"].as_array().expect("costs");
    assert_eq!(costs.len(), EDGE_COSTS.len(), "one oracle reply per cost");
    for (cost, py) in EDGE_COSTS.iter().zip(costs) {
        let fp = stamp::cost_to_fp(*cost);
        assert_eq!(Some(u64::from(fp)), py["fp"].as_u64(), "cost_to_fp({cost})");
        assert_eq!(hex::encode(stamp::cost_to_bytes(*cost)), py["bytes"], "cost_to_bytes({cost})");
        assert_eq!(Some(stamp::quantize_cost(*cost)), py["quantized"].as_f64(), "quantize({cost})");
        assert_eq!(target_hex(stamp::target_from_cost(*cost)), py["target"], "target({cost})");
    }
    let targets = reply["targets"].as_array().expect("targets");
    assert_eq!(targets.len(), fps.len(), "one oracle reply per fp");
    for (fp, py) in fps.iter().zip(targets) {
        let target = stamp::target_from_fp(*fp).expect("capped fp");
        assert_eq!(target_hex(target), py["target"], "target_from_fp({fp})");
        assert_eq!(hex::encode(stamp::fp_to_bytes(*fp)), py["bytes"], "fp_to_bytes({fp})");
        assert_eq!(Some(stamp::cost_from_fp(*fp)), py["cost"].as_f64(), "cost_from_fp({fp})");
    }
    let replies = reply["stamps"].as_array().expect("stamps");
    assert_eq!(replies.len(), stamps.len(), "one oracle reply per stamp input");
    for ((material, candidate, rounds, cost), py) in stamps.iter().zip(replies) {
        let label = format!(
            "material={} stamp={} rounds={rounds} cost={cost}",
            hex::encode(material),
            hex::encode(candidate)
        );
        let workblock = stamp::stamp_workblock(material, *rounds);
        assert_eq!(hex::encode(Sha256::digest(&workblock)), py["wb_sha"], "workblock {label}");
        assert_eq!(
            Some(stamp::stamp_value(&workblock, candidate)),
            py["value"].as_f64(),
            "value {label}"
        );
        assert_eq!(
            Some(u64::from(stamp::stamp_value_legacy(&workblock, candidate))),
            py["legacy"].as_u64(),
            "legacy {label}"
        );
        assert_eq!(
            Some(stamp::stamp_valid(candidate, *cost, &workblock)),
            py["valid"].as_bool(),
            "valid {label}"
        );
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn generator(python_repo: &str, args: &[&std::ffi::OsStr]) -> std::process::Output {
    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    Command::new(python)
        .current_dir(repo_root())
        .arg("tools/scripts/generate_rns_1_6_2_stamp_vectors.py")
        .arg("--reference")
        .arg(python_repo)
        .args(args)
        .env("PYTHONPATH", python_repo)
        .output()
        .expect("run the stamp vector generator")
}

/// A scratch directory under `target/rns16-verify/`, where `python_verify.rs` writes its
/// records, removed when dropped so a failing assertion leaves nothing behind.
struct ProbeDir(PathBuf);

impl ProbeDir {
    fn new(name: &str) -> Self {
        let dir = std::env::var("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| repo_root().join("target"))
            .join("rns16-verify")
            .join(format!("stamp-probe-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create probe scratch dir");
        Self(dir)
    }
}

impl Drop for ProbeDir {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("could not remove {}: {error}", self.0.display());
        }
    }
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn verify_dispatcher_refuses_unknown_kinds_and_understamped_records() {
    let python_repo = std::env::var("RETICULUM_PY_REPO").expect("set RETICULUM_PY_REPO");
    let dir = ProbeDir::new("verify");
    let fixture: Value =
        serde_json::from_str(include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json"))
            .expect("stamp fixture json");
    let file = fixture["dstamp"]["file"].as_str().expect("dstamp file hex");
    let material = fixture["announce"]["stamp_material"].as_str().expect("stamp material hex");
    let required = fixture["announce"]["required_cost"].as_f64().expect("required announce cost");
    let dstamp = |hex: &str, material: &str, required: f64| {
        json!([{"kind": "dstamp", "hex": hex, "params": {
            "destination_hash": fixture["dstamp"]["destination_hash"],
            "material": material,
            "required": required,
            "stamp": fixture["dstamp"]["stamp"],
        }}])
    };
    // The file is msgpack `{"v": 1, "stamp": bin8(14), "value": .., "generated": ..}`
    // (`RNS/Stamps.py:999-1018`); these edits hit one load check each.
    let wrong_version = file.replacen("a17601", "a17602", 1);
    let short_stamp =
        file.replacen("c40ef178ad42d80e00000000008c7e90", "c40df178ad42d80e00000000008c7e", 1);
    let mut other_material = material.to_string();
    other_material.replace_range(..2, if material.starts_with("00") { "01" } else { "00" });
    for edited in [&wrong_version, &short_stamp] {
        assert_ne!(edited, file, "the dstamp fixture has the bytes the edit replaces");
    }
    let cases = [
        ("unknown-kind", json!([{"kind": "bogus", "hex": "00", "params": {}}]), false),
        ("missing-kind", json!([{"hex": "00"}]), false),
        (
            "accepted-then-unknown",
            json!([{"kind": "stamp", "hex": "00", "params": {"material": "", "cost": 0}},
                   {"kind": "bogus", "hex": "00", "params": {}}]),
            false,
        ),
        (
            "understamped",
            json!([{"kind": "stamp", "hex": "00", "params": {"material": "", "cost": 100}}]),
            false,
        ),
        (
            "cost-zero",
            json!([{"kind": "stamp", "hex": "00", "params": {"material": "", "cost": 0}}]),
            true,
        ),
        ("dstamp-at-required-cost", dstamp(file, material, required), true),
        ("dstamp-understamped", dstamp(file, material, 100.0), false),
        ("dstamp-other-material", dstamp(file, &other_material, required), false),
        ("dstamp-wrong-version", dstamp(&wrong_version, material, required), false),
        ("dstamp-short-stamp", dstamp(&short_stamp, material, 0.0), false),
        ("dstamp-not-msgpack", dstamp("00", material, 0.0), false),
    ];
    for (name, records, accepted) in cases {
        let path = dir.0.join(format!("{name}.json"));
        std::fs::write(&path, records.to_string()).expect("write records");
        let output = generator(&python_repo, &["--verify".as_ref(), path.as_os_str()]);
        assert_eq!(
            output.status.success(),
            accepted,
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn check_mode_rejects_a_drifted_fixture() {
    let python_repo = std::env::var("RETICULUM_PY_REPO").expect("set RETICULUM_PY_REPO");
    let fixture = include_str!("../../test-support/fixtures/rns_1_6_2_stamps.json");
    let dir = ProbeDir::new("check");
    let pristine = dir.0.join("pristine.json");
    std::fs::write(&pristine, fixture).expect("write pristine copy");
    let ok =
        generator(&python_repo, &["--check".as_ref(), "--output".as_ref(), pristine.as_os_str()]);
    assert!(ok.status.success(), "pristine copy: {}", String::from_utf8_lossy(&ok.stderr));

    let drifted = dir.0.join("drifted.json");
    let edited = fixture.replacen("\"valid\": true", "\"valid\": false", 1);
    assert_ne!(edited, fixture, "the fixture has a valid vector to flip");
    std::fs::write(&drifted, edited).expect("write drifted copy");
    let bad =
        generator(&python_repo, &["--check".as_ref(), "--output".as_ref(), drifted.as_os_str()]);
    assert!(!bad.status.success(), "--check accepted a hand-edited fixture");
}
