// Serialises the live tests within this binary: each one runs its own rnsd
// and peer, and their RNS log output is read back by the test.
static INTEROP_LOCK: StdMutex<()> = StdMutex::new(());

// A test that panicked while holding the lock leaves it poisoned; the next
// test still needs it.
fn interop_lock() -> MutexGuard<'static, ()> {
    INTEROP_LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

struct InteropPaths {
    python_bin: String,
    reticulum_py_repo: PathBuf,
}

// `RETICULUM_PY_REPO` defaults to a `reticulum` checkout beside this
// repository, and a relative value is taken from the repository root.
fn interop_paths() -> InteropPaths {
    let python_bin = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let reticulum_py_repo = std::env::var("RETICULUM_PY_REPO")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root.join("../reticulum"));
    let reticulum_py_repo = if reticulum_py_repo.is_absolute() {
        reticulum_py_repo
    } else {
        repo_root.join(reticulum_py_repo)
    };
    InteropPaths { python_bin, reticulum_py_repo }
}

fn free_tcp_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .expect("bind ephemeral port")
        .local_addr()
        .expect("local addr")
        .port()
}
