//! Live interop with a pinned Python RNS 1.6.2 rnsd. The Rust transport is
//! a local client of its shared instance, or a TCP client of rnsd running as
//! a transport node with a TCPServerInterface; a Python program is a second
//! local client of the same rnsd.
#![cfg(unix)]

use std::fs;
use std::future::Future;
use std::io::{BufRead as _, BufReader};
use std::net::{SocketAddr, TcpListener};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex as StdMutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rand_core::{OsRng, RngCore as _};
use rns_core::identity::PrivateIdentity;
use rns_transport::destination::link::{LinkEvent, LinkEventData};
use rns_transport::destination::request::{InboundRequest, RequestAllow, RequestResponse};
use rns_transport::destination::{DestinationName, SingleInputDestination};
use rns_transport::hash::AddressHash;
use rns_transport::identity_bridge::to_transport_private_identity;
use rns_transport::iface::tcp_client::TcpClient;
use rns_transport::resource::{ResourceEventKind, MAPHASH_LEN, WINDOW};
use rns_transport::stamp::StampPolicy;
use rns_transport::transport::shared_instance_rpc::{
    blocked_until, path_table, rate_table, PathRow, PathState, RpcEndpoint, RpcKey,
};
use rns_transport::transport::{
    AnnounceEvent, SharedInstanceEndpoint, SharedInstanceOptions, Transport, TransportConfig,
};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::Instant;

const PINNED: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";

include!("python_rns_1_6_interop_parts/env.rs");
include!("python_rns_1_6_interop_parts/harness.rs");
include!("python_rns_1_6_interop_parts/scenarios.rs");
include!("python_rns_1_6_interop_parts/resources.rs");
include!("python_rns_1_6_interop_parts/rate_table.rs");
include!("python_rns_1_6_interop_parts/requests.rs");
include!("python_rns_1_6_interop_parts/resource_retry_budget.rs");
include!("python_rns_1_6_interop_parts/concurrent_links.rs");

fn assert_pinned_checkout(repo: &Path) {
    let revision = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {}", repo.display());
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED);
}

// The interop lock is held by this synchronous frame, never inside the test
// future, so no guard lives across an await.
fn run_live(test: impl Future<Output = ()>) {
    let _interop = interop_lock();
    assert_pinned_checkout(&interop_paths().reticulum_py_repo);
    let runtime =
        tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
    runtime.block_on(test);
}

// As `run_live`, on worker threads, for a test whose tasks must run in
// parallel.
fn run_live_multi_thread(test: impl Future<Output = ()>) {
    let _interop = interop_lock();
    assert_pinned_checkout(&interop_paths().reticulum_py_repo);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("tokio runtime");
    runtime.block_on(test);
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn announce_path_and_app_data_local() {
    run_live(run_announce_path_and_app_data(Topology::LocalClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn announce_path_and_app_data_tcp() {
    run_live(run_announce_path_and_app_data(Topology::TcpClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn links_both_ways_and_restart_local() {
    run_live(run_links_both_ways_and_restart(Topology::LocalClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn links_both_ways_and_restart_tcp() {
    run_live(run_links_both_ways_and_restart(Topology::TcpClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn resource_64k_both_ways_local() {
    run_live(run_resources_both_ways(Topology::LocalClient, None));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn resource_64k_both_ways_tcp() {
    run_live(run_resources_both_ways(Topology::TcpClient, None));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn empty_advert_hashmap_small_mtu_local() {
    run_live(run_resources_both_ways(Topology::LocalClient, Some(300)));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn empty_advert_hashmap_small_mtu_tcp() {
    run_live(run_resources_both_ways(Topology::TcpClient, Some(300)));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn rate_table_reports_blocked_until() {
    run_live(run_rate_table_reports_blocked_until());
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn request_data_bytes_both_forms_local() {
    run_live(run_request_data_bytes_both_forms(Topology::LocalClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn resource_retry_budget_resets_on_new_parts_local() {
    run_live(run_resource_retry_budget_resets_on_new_parts(Topology::LocalClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn concurrent_links_share_one_link_local() {
    run_live_multi_thread(run_concurrent_links_share_one_link(Topology::LocalClient));
}

#[test]
#[ignore = "requires RETICULUM_PY_REPO at the pinned Python Reticulum 1.6.2 checkout and LXMF_PYTHON_BIN; CI runs it in the verify.yml hil-pr step"]
fn concurrent_links_share_one_link_tcp() {
    run_live_multi_thread(run_concurrent_links_share_one_link(Topology::TcpClient));
}
