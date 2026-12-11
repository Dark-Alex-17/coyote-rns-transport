use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use rns_transport::hash::AddressHash;
use rns_transport::identity::PrivateIdentity;
use rns_transport::packet::Packet;
use rns_transport::rand_core::OsRng;
use rns_transport::stamp::{self, PathRequestStampExt, StampPolicy, PATH_REQUEST_STAMPED_LENGTH};
use rns_transport::transport::{Transport, TransportConfig};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tokio::time::timeout;

use super::accept_within::accept_within;
use super::path_request_ingress::{read_until, ANSWER_DEADLINE, QUEUED_ON_ONE_IFACE};
use super::spawn_plain_client::spawn_plain_client;
use super::wait_until::wait_until;
use super::{bytes, cost, fixture, PINNED_RETICULUM};

/// The cost the understamped Rust stamp must miss.
const UNDERSTAMPED_COST: f64 = 12.5;
const RECONNECT_WAIT: Duration = Duration::from_secs(60);
const STOP_WAIT: Duration = Duration::from_secs(10);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn verify_dir() -> PathBuf {
    std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root().join("target"))
        .join("rns16-verify")
}

/// A records file removed when dropped, so a failing assertion leaves nothing behind.
struct RecordsFile(PathBuf);

impl Drop for RecordsFile {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.0) {
            eprintln!("could not remove {}: {error}", self.0.display());
        }
    }
}

/// A stamp of `material` valid at `cost`, from a counter search so every run writes the
/// same records.
fn search_stamp(material: &[u8], cost: f64, expand_rounds: u32) -> Vec<u8> {
    let workblock = stamp::stamp_workblock(material, expand_rounds);
    let material_digest = Sha256::digest(material);
    let limit = search_limit(cost);
    (0_u64..)
        .take(limit)
        .map(|counter| [&material_digest[..6], &counter.to_be_bytes()].concat())
        .find(|candidate| stamp::stamp_valid(candidate, cost, &workblock))
        .unwrap_or_else(|| panic!("no stamp at cost {cost} within {limit} candidates"))
}

/// `1 << (ceil(cost) + 6)` candidates: at least 64 expected hits, so a miss is a bug.
fn search_limit(cost: f64) -> usize {
    1_usize
        .checked_shl(cost.ceil() as u32 + 6)
        .unwrap_or_else(|| panic!("cost {cost} is too high for a counter search"))
}

pub(super) fn stamp_record(
    stamp_bytes: &[u8],
    material: &[u8],
    cost: f64,
    expand_rounds: u32,
) -> Value {
    json!({
        "kind": "stamp",
        "hex": hex::encode(stamp_bytes),
        "params": {"material": hex::encode(material), "cost": cost, "expand_rounds": expand_rounds},
    })
}

pub(super) fn run_python_verify(python_repo: &str, records: &[Value], name: &str) -> Output {
    let dir = verify_dir();
    std::fs::create_dir_all(&dir).expect("create the verify record directory");
    let records_file = RecordsFile(dir.join(format!("{name}-{}.json", std::process::id())));
    std::fs::write(&records_file.0, serde_json::to_vec_pretty(records).expect("records serialize"))
        .expect("write verify records");
    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    Command::new(python)
        .current_dir(repo_root())
        .arg("tools/scripts/generate_rns_1_6_2_stamp_vectors.py")
        .arg("--reference")
        .arg(python_repo)
        .arg("--verify")
        .arg(&records_file.0)
        .env("PYTHONPATH", python_repo)
        .output()
        .expect("run the pinned Python stamp verifier")
}

/// The `RETICULUM_PY_REPO` checkout, after checking it is at [`PINNED_RETICULUM`].
pub(super) fn pinned_python_repo() -> String {
    let python_repo = std::env::var("RETICULUM_PY_REPO")
        .expect("set RETICULUM_PY_REPO to the pinned Python Reticulum checkout");
    let revision = Command::new("git")
        .args(["-C", &python_repo, "rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {python_repo}");
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED_RETICULUM);
    python_repo
}

#[test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
fn rust_stamps_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();

    let mut records = Vec::new();
    for (cost, expand_rounds) in [(0.0, 0), (4.0, 0), (8.5, 0), (12.5, 0), (4.0, 20)] {
        let material = Sha256::digest(format!("rust-verify-{cost}-{expand_rounds}")).to_vec();
        let found = search_stamp(&material, cost, expand_rounds);
        records.push(stamp_record(&found, &material, cost, expand_rounds));
    }
    let fixture = fixture();
    let valid_fixture_stamps = fixture["stamps"]
        .as_array()
        .expect("stamps")
        .iter()
        .filter(|case| case["valid"] == true && cost(case) >= 12.0)
        .take(6);
    for case in valid_fixture_stamps {
        let rounds = u32::try_from(case["expand_rounds"].as_u64().expect("rounds")).expect("u32");
        records.push(stamp_record(
            &bytes(case, "stamp"),
            &bytes(case, "material"),
            cost(case),
            rounds,
        ));
    }
    let output = run_python_verify(&python_repo, &records, "rust_stamps_validate_in_pinned_python");
    assert!(
        output.status.success(),
        "pinned Python rejected a Rust stamp: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout).trim());

    let material = Sha256::digest(b"rust-verify-understamped").to_vec();
    let workblock = stamp::stamp_workblock(&material, 0);
    let limit = search_limit(UNDERSTAMPED_COST);
    let understamped = (0_u64..)
        .take(limit)
        .map(|counter| counter.to_be_bytes().to_vec())
        .find(|candidate| !stamp::stamp_valid(candidate, UNDERSTAMPED_COST, &workblock))
        .unwrap_or_else(|| {
            panic!(
                "no understamped candidate at cost {UNDERSTAMPED_COST} within {limit} candidates"
            )
        });
    let rejected = run_python_verify(
        &python_repo,
        &[stamp_record(&understamped, &material, UNDERSTAMPED_COST, 0)],
        "rust_stamps_validate_in_pinned_python_rejects",
    );
    assert!(!rejected.status.success(), "pinned Python accepted an understamped Rust stamp");
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(stderr.contains("rejected"), "Python refused the record itself: {stderr}");
}

fn path_request_record(data: &[u8]) -> Value {
    json!({
        "kind": "path_request",
        "hex": hex::encode(data),
        "params": {"destination_hash": hex::encode(&data[..16]), "tag": hex::encode(&data[32..48])},
    })
}

/// The data of the stamped path request a transport on the Python 1.6.2 policy puts on a
/// raw loopback stream when asked for `destination`; its stamped path request worker
/// sends it after the call returns.
#[deny(clippy::await_holding_invalid_type)]
async fn emitted_path_request(destination: AddressHash) -> Vec<u8> {
    let mut config =
        TransportConfig::new("pr-verify", &PrivateIdentity::new_from_rand(OsRng), false);
    config.set_stamp_policy(StampPolicy::python_1_6_2());
    let transport = Transport::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a loopback listener binds");
    let endpoint = listener.local_addr().expect("the listener has an address");
    let (_iface, status) = spawn_plain_client(&transport, endpoint, RECONNECT_WAIT).await;
    let mut stream = accept_within(&listener, "the client's connect").await;
    wait_until("the client to count its stream", || status.connected_streams() >= 1).await;

    let dispatch = transport.request_path(&destination, None, None).await;
    assert_eq!(dispatch, QUEUED_ON_ONE_IFACE, "queued for the worker, nothing sent inline");
    let is_stamped = |packet: &Packet| packet.data.len() == PATH_REQUEST_STAMPED_LENGTH;
    let requests: Vec<_> =
        read_until(&mut stream, ANSWER_DEADLINE, |packets| packets.iter().any(is_stamped))
            .await
            .into_iter()
            .filter(is_stamped)
            .collect();
    assert_eq!(requests.len(), 1, "one stamped path request on the stream");
    timeout(STOP_WAIT, transport.stop()).await.expect("transport stop completes");
    requests[0].data.as_slice().to_vec()
}

#[tokio::test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn rust_path_request_stamps_validate_in_pinned_python() {
    let python_repo = pinned_python_repo();
    let cost = StampPolicy::python_1_6_2().pr_cost();
    let destination = AddressHash::new_from_rand(OsRng);
    let data = emitted_path_request(destination).await;
    assert_eq!(&data[..16], destination.as_slice());
    let (request, ext) = PathRequestStampExt::split_request(&data).expect("a stamped request");
    let tag = &request[32..48];
    assert!(
        ext.expect("a stamp block").validate(destination.as_slice(), tag, cost),
        "the emitted stamp meets the cost it was ground at"
    );
    let output = run_python_verify(
        &python_repo,
        &[path_request_record(&data)],
        "rust_path_request_stamps_validate_in_pinned_python",
    );
    assert!(
        output.status.success(),
        "pinned Python rejected a Rust path request: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout).trim());

    let understamped = (0_u64..)
        .take(search_limit(cost))
        .map(|counter| {
            let mut stamp = [0_u8; 14];
            stamp[6..].copy_from_slice(&counter.to_be_bytes());
            PathRequestStampExt::new(stamp)
        })
        .find(|ext| !ext.validate(destination.as_slice(), tag, cost))
        .expect("an understamped path request stamp");
    let understamped = [request, &understamped.to_bytes()].concat();
    let rejected = run_python_verify(
        &python_repo,
        &[path_request_record(&understamped)],
        "rust_path_request_stamps_validate_in_pinned_python_rejects",
    );
    assert!(!rejected.status.success(), "pinned Python accepted an understamped path request");
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(stderr.contains("rejected"), "Python refused the record itself: {stderr}");
}
