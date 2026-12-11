// A stamp file the transport writes, loaded by the pinned Python 1.6.2
// `RNS.Stamps.load_destination_stamp` through the `dstamp` kind of
// `tools/scripts/generate_rns_1_6_2_stamp_vectors.py --verify`.

/// A records file removed when dropped, so a failing assertion leaves nothing behind.
struct RecordsFile(PathBuf);

impl Drop for RecordsFile {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.0) {
            log::warn!("could not remove {}: {error}", self.0.display());
        }
    }
}

#[tokio::test]
#[deny(clippy::await_holding_invalid_type)]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_rust_written_stamp_file_loads_in_pinned_python() {
    const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
    const TEST_NAME: &str = "a_rust_written_stamp_file_loads_in_pinned_python";
    let python_repo = std::env::var("RETICULUM_PY_REPO")
        .expect("set RETICULUM_PY_REPO to the pinned Python Reticulum checkout");
    let revision = std::process::Command::new("git")
        .args(["-C", &python_repo, "rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {python_repo}");
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED_RETICULUM);

    install_test_logger();
    let root = tempfile::tempdir().expect("storage root");
    let gate = GatedGrind::default();
    gate.release();
    let transport = stamp_storing_transport("stamp-store-python", root.path(), gate.grind());
    let destination = transport.register_destination(emit_fixture_destination()).await;
    let path = stamp_file_path(root.path());
    wait_for_stored_stamp(&path, &emit_fixture_stamp()).await;
    let (address, material) = {
        let destination = destination.lock().await;
        (destination.desc.address_hash, destination.stamp_material())
    };
    transport.stop().await;

    let record = serde_json::json!({
        "kind": "dstamp",
        "hex": hex::encode(std::fs::read(&path).expect("stamp file")),
        "params": {
            "destination_hash": address.to_hex_string(),
            "material": hex::encode(material),
            "required": crate::stamp::DESTINATION_COST,
            "stamp": hex::encode(emit_fixture_stamp()),
        },
    });
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root.join("target"))
        .join("rns16-verify");
    std::fs::create_dir_all(&dir).expect("create the verify record directory");
    let records_file = RecordsFile(dir.join(format!("{TEST_NAME}.json")));
    let records = serde_json::to_vec_pretty(&[record]).expect("records serialize");
    std::fs::write(&records_file.0, records).expect("write verify records");
    let records_path =
        std::fs::canonicalize(&records_file.0).expect("absolute verify records path");

    let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    let output = std::process::Command::new(python)
        .current_dir(&repo_root)
        .arg("tools/scripts/generate_rns_1_6_2_stamp_vectors.py")
        .arg("--reference")
        .arg(&python_repo)
        .arg("--verify")
        .arg(&records_path)
        .env("PYTHONPATH", &python_repo)
        .output()
        .expect("run the pinned Python stamp verifier");
    assert!(
        output.status.success(),
        "pinned Python did not load the Rust-written stamp file: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    log::info!("{}", String::from_utf8_lossy(&output.stdout).trim());
}
