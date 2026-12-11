//! Spec-first exhaustive sweep of `rns_transport::stamp` against the pinned Python module.
//!
//! Where `rns_1_6_2_stamps_probe.rs` checks chosen edges, this sweep covers whole domains:
//! every capped fixed-point target (`RNS/Stamps.py:937-949`), every two-byte cost encoding
//! (`:919-932`), every exact half step of `floor(cost * 256 + 0.5)` (`:915-917`) plus
//! hash-drawn floats, and thousands of hash-drawn stamp products for `stamp_value`,
//! `stamp_value_legacy` and `stamp_valid` (`:176-276`). Inputs are derived from SHA-256 of a
//! label, never from the committed fixture or the implementation.

use std::io::Write;
use std::process::{Command, Stdio};

use rns_transport::stamp::{self, Target};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
const STAMP_DRAWS: u64 = 4000;
const COST_DRAWS: u64 = 4000;

const PYTHON_ORACLE: &str = r#"
import json, struct, sys
import RNS
import RNS.Stamps as S
RNS.loglevel = RNS.LOG_NONE
req = json.load(sys.stdin)
def cost(bits): return struct.unpack(">d", bytes.fromhex(bits))[0]
def thex(t): return "unbounded" if t >= 1 << 256 else t.to_bytes(32, "big").hex()
out = {"version": RNS.__version__}
out["fp_targets"] = [thex(S.target_from_fp(fp)) for fp in range(0, 25601)]
out["byte_costs"] = [S.cost_from_bytes(bytes((i >> 8, i & 0xff))) for i in range(65536)]
out["costs"] = []
for bits in req["costs"]:
    c = cost(bits)
    out["costs"].append([S.cost_to_fp(c), S.cost_to_bytes(c).hex(), S.quantize_cost(c)])
out["stamps"] = []
for r in req["stamps"]:
    wb = bytes.fromhex(r["wb"]); st = bytes.fromhex(r["stamp"])
    out["stamps"].append([S.stamp_value(wb, st), S.stamp_value_legacy(wb, st),
                          [S.stamp_valid(st, cost(c), wb) for c in r["costs"]]])
json.dump(out, sys.stdout)
"#;

fn draw(label: &str, index: u64) -> [u8; 32] {
    Sha256::digest(format!("stamp-sweep-{label}-{index}")).into()
}

fn bits(cost: f64) -> String {
    format!("{:016x}", cost.to_bits())
}

fn target_hex(target: Target) -> String {
    target.to_be_bytes().map_or_else(|| "unbounded".to_string(), hex::encode)
}

/// Every exact half step `k/512` across the clamp range, then hash-drawn floats in `[-5, 130)`.
fn sweep_costs() -> Vec<f64> {
    let mut costs: Vec<f64> = (0..=51_300).map(|k| f64::from(k) / 512.0).collect();
    costs.extend((0..COST_DRAWS).map(|i| {
        let d = draw("cost", i);
        let unit = u64::from_be_bytes(d[..8].try_into().expect("8 bytes")) as f64 / u64::MAX as f64;
        -5.0 + unit * 135.0
    }));
    costs
}

/// (workblock, stamp, costs): the stamp's own value, one grid step either side, and a draw.
fn sweep_stamps() -> Vec<(Vec<u8>, Vec<u8>, Vec<f64>)> {
    (0..STAMP_DRAWS)
        .map(|i| {
            let d = draw("stamp", i);
            let wb_len = usize::from(d[0] % 3) * 32;
            let workblock = draw("wb", i)[..wb_len.min(32)].repeat(wb_len / 32);
            let candidate = d[1..1 + usize::from(d[1] % 31) + 1].to_vec();
            let value = stamp::stamp_value(&workblock, &candidate);
            let costs =
                vec![value, value - 1.0 / 256.0, value + 1.0 / 256.0, f64::from(d[31] % 12)];
            (workblock, candidate, costs)
        })
        .collect()
}

fn run_oracle(python_repo: &str, request: &Value) -> Value {
    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    let mut child = Command::new(python)
        .args(["-c", PYTHON_ORACLE])
        .env("PYTHONPATH", python_repo)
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
    serde_json::from_slice(&output.stdout).expect("oracle json")
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn whole_domains_match_pinned_python() {
    let python_repo = std::env::var("RETICULUM_PY_REPO").expect("set RETICULUM_PY_REPO");
    let revision = Command::new("git")
        .args(["-C", &python_repo, "rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {python_repo}");
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED_RETICULUM);

    let costs = sweep_costs();
    let stamps = sweep_stamps();
    let request = json!({
        "costs": costs.iter().map(|c| bits(*c)).collect::<Vec<_>>(),
        "stamps": stamps.iter().map(|(wb, st, cs)| json!({
            "wb": hex::encode(wb), "stamp": hex::encode(st),
            "costs": cs.iter().map(|c| bits(*c)).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    });
    let reply = run_oracle(&python_repo, &request);
    assert_eq!(reply["version"], "1.6.2");

    let fp_targets = reply["fp_targets"].as_array().expect("fp_targets");
    assert_eq!(fp_targets.len(), 25_601);
    for (fp, py) in (0_u16..=25_600).zip(fp_targets) {
        let target = stamp::target_from_fp(fp).expect("capped fp has a target");
        assert_eq!(target_hex(target), py.as_str().expect("hex"), "target_from_fp({fp})");
    }
    assert_eq!(stamp::target_from_fp(25_601), None, "Python asserts above the cap");

    let byte_costs = reply["byte_costs"].as_array().expect("byte_costs");
    for (i, py) in (0_u32..65_536).zip(byte_costs) {
        let encoded = [(i >> 8) as u8, (i & 0xff) as u8];
        assert_eq!(Some(stamp::cost_from_bytes(encoded)), py.as_f64(), "cost_from_bytes({i:04x})");
        assert_eq!(stamp::fp_to_bytes(stamp::fp_from_bytes(encoded)), encoded, "byte round trip");
    }

    let cost_replies = reply["costs"].as_array().expect("costs");
    assert_eq!(cost_replies.len(), costs.len());
    for (cost, py) in costs.iter().zip(cost_replies) {
        assert_eq!(Some(u64::from(stamp::cost_to_fp(*cost))), py[0].as_u64(), "cost_to_fp({cost})");
        assert_eq!(hex::encode(stamp::cost_to_bytes(*cost)), py[1], "cost_to_bytes({cost})");
        assert_eq!(Some(stamp::quantize_cost(*cost)), py[2].as_f64(), "quantize_cost({cost})");
    }

    let stamp_replies = reply["stamps"].as_array().expect("stamps");
    assert_eq!(stamp_replies.len(), stamps.len());
    let mut fractional = 0;
    for ((workblock, candidate, cs), py) in stamps.iter().zip(stamp_replies) {
        let label = format!("wb={} stamp={}", hex::encode(workblock), hex::encode(candidate));
        let value = stamp::stamp_value(workblock, candidate);
        assert_eq!(Some(value), py[0].as_f64(), "stamp_value {label}");
        if value.fract() != 0.0 {
            fractional += 1;
        }
        let legacy = stamp::stamp_value_legacy(workblock, candidate);
        assert_eq!(Some(u64::from(legacy)), py[1].as_u64(), "stamp_value_legacy {label}");
        let valid = py[2].as_array().expect("valid list");
        for (cost, py_valid) in cs.iter().zip(valid) {
            assert_eq!(
                Some(stamp::stamp_valid(candidate, *cost, workblock)),
                py_valid.as_bool(),
                "stamp_valid cost={cost} {label}"
            );
        }
    }
    assert!(fractional > STAMP_DRAWS / 2, "the sweep exercises fractional values");
}
