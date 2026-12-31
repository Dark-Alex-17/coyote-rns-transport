const RNSD_START: Duration = Duration::from_secs(30);
const STEP: Duration = Duration::from_secs(20);
const TRANSFER: Duration = Duration::from_secs(60);
const RPC_CALL: Duration = Duration::from_secs(5);
const PEER_TIMEOUT: Duration = Duration::from_secs(240);
const TEARDOWN: Duration = Duration::from_secs(5);
// rnsd files a re-announce at the same hop count only when its emission
// second is later than the one on file (RNS/Transport.py:2631).
const REANNOUNCE_GAP: Duration = Duration::from_millis(1100);
const APP_NAME: &str = "coyote_interop";
const ASPECT: &str = "rns16";
// Python 1.6.2 drops unstamped announces and path requests and offers no
// config switch to stop enforcing (RNS/Transport.py:192-193,
// RNS/Reticulum.py:536-539), so every node stamps. Its default announce
// value of 25 takes a single-core Python peer minutes to grind
// (RNS/Transport.py:201); every Python process takes this cost and value
// instead. The Rust node still grinds to its floor of 25, above this cost.
const ANNOUNCE_COST: f64 = 8.0;
// The Python peer grinds a link request stamp at the cost the Rust
// destination announces (RNS/Link.py:319,372) and gives up after
// LINK_STAMP_TIMEOUT, 15 s (RNS/Link.py:358-362, RNS/Transport.py:205).
// On the pure-Python crypto backend the default cost of 12.5 misses that
// often enough to flake; 8 still exercises the stamped request.
const LINK_COST: f64 = 8.0;

// Drains a child's stdout and stderr into one buffer from the moment it is
// spawned, so RNS log output cannot fill a pipe and stall the child, and
// lets the test gate on its output instead of sleeping. The buffer is
// printed when the test panics, after both drains have joined.
struct LogTail {
    label: String,
    lines: Arc<StdMutex<String>>,
    changed: Arc<tokio::sync::Notify>,
    drains: Vec<std::thread::JoinHandle<()>>,
}

impl LogTail {
    fn follow(label: String, child: &mut Child) -> Self {
        let mut tail =
            Self { label, lines: Arc::default(), changed: Arc::default(), drains: Vec::new() };
        let stdout = tail.drain(child.stdout.take().expect("child stdout"));
        let stderr = tail.drain(child.stderr.take().expect("child stderr"));
        tail.drains = vec![stdout, stderr];
        tail
    }

    fn drain(&self, pipe: impl std::io::Read + Send + 'static) -> std::thread::JoinHandle<()> {
        let lines = self.lines.clone();
        let changed = self.changed.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(pipe).lines() {
                let line = match line {
                    Ok(line) => line,
                    Err(err) if err.kind() == std::io::ErrorKind::InvalidData => continue,
                    Err(_) => break,
                };
                {
                    let mut lines = lines.lock().expect("log tail lock");
                    lines.push_str(&line);
                    lines.push('\n');
                }
                changed.notify_waiters();
            }
        })
    }

    fn snapshot(&self) -> String {
        self.lines.lock().expect("log tail lock").clone()
    }

    // The `Notified` future is created before the scan, so output appended
    // between the scan and the await still wakes the loop.
    async fn wait_for<T>(
        &self,
        what: &str,
        deadline: Duration,
        find: impl Fn(&str) -> Option<T>,
    ) -> T {
        tokio::time::timeout(deadline, async {
            loop {
                let changed = self.changed.notified();
                if let Some(found) = find(&self.snapshot()) {
                    return found;
                }
                changed.await;
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!("timed out after {deadline:?} waiting for {what} in the {} output", self.label)
        })
    }
}

impl Drop for LogTail {
    fn drop(&mut self) {
        let deadline = std::time::Instant::now() + TEARDOWN;
        while !self.drains.iter().all(std::thread::JoinHandle::is_finished)
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(20));
        }
        for drain in self.drains.drain(..) {
            if drain.is_finished() {
                let _ = drain.join();
            } else {
                eprintln!("{} output still open after {TEARDOWN:?}; leaving its drain", self.label);
            }
        }
        if std::thread::panicking() {
            eprintln!("{} output:\n{}", self.label, self.snapshot());
        }
    }
}

// Each Python process leads its own process group and is torn down with
// SIGKILL to the whole group: its SIGINT and SIGTERM handlers end in
// `os._exit` (RNS/Reticulum.py:216-225, RNS/__init__.py:358-363), which is
// no cleaner, and the group kill leaves nothing it started behind.
// The tail drops after the kill, so its drains see EOF and join.
struct Process {
    child: Child,
    log: LogTail,
}

impl Process {
    fn spawn(label: String, command: &mut Command) -> Self {
        let mut child = command
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|err| panic!("spawn {label}: {err}"));
        let log = LogTail::follow(label, &mut child);
        Self { child, log }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let group = format!("-{}", self.child.id());
        match Command::new("kill").args(["-KILL", "--", &group]).spawn() {
            Ok(mut kill) => reap(&mut kill, &format!("kill {group}")),
            Err(err) => eprintln!("kill process group {group}: {err}"),
        }
        reap(&mut self.child, &self.log.label);
    }
}

fn reap(child: &mut Child, label: &str) {
    let deadline = std::time::Instant::now() + TEARDOWN;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                eprintln!("{label} still running {TEARDOWN:?} after SIGKILL");
                break;
            }
            Err(err) => {
                eprintln!("wait for {label}: {err}");
                break;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Topology {
    LocalClient,
    TcpClient,
}

fn loopback(port: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], port))
}

// One rnsd per test: the shared instance both the Python peer and, in the
// local-client topology, the Rust transport attach to, and in the
// TCP-client topology a transport node with a TCPServerInterface.
struct Rnsd16 {
    process: Process,
    scratch: tempfile::TempDir,
    shared_port: u16,
    control_port: u16,
    rpc_key: String,
    tcp_port: Option<u16>,
}

impl Rnsd16 {
    async fn spawn(label: &str, topology: Topology) -> Self {
        Self::spawn_with_server_lines(label, topology, "").await
    }

    /// `server_lines` are appended to the TCPServerInterface section of the
    /// TCP-client topology.
    async fn spawn_with_server_lines(label: &str, topology: Topology, server_lines: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("python-rns16-interop");
        fs::create_dir_all(&base).expect("create the interop scratch root");
        let scratch = tempfile::Builder::new()
            .prefix(&format!("{label}-{}-", std::process::id()))
            .tempdir_in(&base)
            .expect("create the interop scratch directory");
        let shared_port = free_tcp_port();
        let control_port = free_tcp_port();
        let mut rpc_key = [0u8; 32];
        OsRng.fill_bytes(&mut rpc_key);
        let rpc_key = hex::encode(rpc_key);
        let tcp_port = matches!(topology, Topology::TcpClient).then(free_tcp_port);
        let mut config = format!(
            "[reticulum]\nenable_transport = {}\n{}discover_interfaces = no\n\n{}\n[logging]\nloglevel = 7\n",
            if tcp_port.is_some() { "yes" } else { "no" },
            instance_lines(shared_port, control_port, &rpc_key),
            stamps_section()
        );
        if let Some(port) = tcp_port {
            // A TCP client rnsd has just spawned counts as a new interface, and
            // rnsd holds announces for unknown destinations arriving on one in
            // a burst (RNS/Interfaces/Interface.py:216-237,
            // RNS/Transport.py:2163-2165), which re-announcing until heard
            // trips.
            config.push_str(&format!(
                "\n[interfaces]\n  [[TCP Server Interface]]\n    type = TCPServerInterface\n    enabled = yes\n    listen_ip = 127.0.0.1\n    listen_port = {port}\n    ingress_control = no\n"
            ));
            for line in server_lines.lines() {
                config.push_str(&format!("    {line}\n"));
            }
        }
        let config_dir = scratch.path().join("rnsd");
        fs::create_dir_all(&config_dir).expect("create the rnsd config directory");
        fs::write(config_dir.join("config"), config).expect("write the rnsd config");

        let paths = interop_paths();
        let process = Process::spawn(
            format!("rnsd {label}"),
            Command::new(&paths.python_bin)
                .args(["-u", "-m", "RNS.Utilities.rnsd", "--config"])
                .arg(&config_dir)
                .env("PYTHONPATH", &paths.reticulum_py_repo),
        );
        // RNS/Reticulum.py:460 logs it once the shared instance port is bound.
        process
            .log
            .wait_for("the shared instance interface", RNSD_START, |log| {
                log.contains("Started shared instance interface").then_some(())
            })
            .await;
        // RNS/Utilities/rnsd.py:56 logs it once Reticulum is up, which is
        // after the RPC listener is bound (RNS/Reticulum.py:406-410).
        process
            .log
            .wait_for("rnsd startup", RNSD_START, |log| {
                log.contains("Started rnsd version").then_some(())
            })
            .await;
        Self { process, scratch, shared_port, control_port, rpc_key, tcp_port }
    }

    fn client_config(&self) -> String {
        format!(
            "[reticulum]\n{}\n{}\n[logging]\nloglevel = 7\n",
            instance_lines(self.shared_port, self.control_port, &self.rpc_key),
            stamps_section()
        )
    }

    fn rpc(&self) -> (RpcEndpoint, RpcKey) {
        let key = RpcKey::from_hex(&self.rpc_key).expect("rnsd RPC key");
        (RpcEndpoint::Tcp(loopback(self.control_port)), key)
    }

    /// Waits until rnsd's path table lists `hash` and returns its row.
    ///
    /// A path request from the Rust TCP client reaches the peer only through
    /// rnsd. When rnsd already has the peer's path, it answers from that
    /// path and also passes the peer's own answer on to the requester
    /// (RNS/Transport.py:4005-4013, :4025-4085, :2747-2772). If the request
    /// arrives first, rnsd forwards it to its local clients without keeping
    /// the requester (:4165-4177), so the peer's answer never leaves rnsd.
    async fn wait_for_path(&self, hash: AddressHash) -> PathRow {
        let (endpoint, key) = self.rpc();
        tokio::time::timeout(STEP, async {
            loop {
                let rows = path_table(&endpoint, &key, None, RPC_CALL).await.expect("path_table");
                if let Some(row) = rows.into_iter().find(|row| row.hash == hash) {
                    return row;
                }
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("rnsd path_table never listed {hash}"))
    }
}

// The peer's config carries the same lines, so it finds the port taken and
// becomes a local client of rnsd (RNS/Reticulum.py:440-484). Without the
// shared `rpc_key` (RNS/Reticulum.py:616-622) each process would derive its
// own from its own transport identity (RNS/Reticulum.py:399-400) and rnsd
// would reject the peer's RPC calls.
fn instance_lines(shared_port: u16, control_port: u16, rpc_key: &str) -> String {
    format!(
        "share_instance = yes\nshared_instance_type = tcp\nshared_instance_port = {shared_port}\ninstance_control_port = {control_port}\nrpc_key = {rpc_key}\n"
    )
}

fn stamps_section() -> String {
    format!("[stamps]\ndestination_cost = {ANNOUNCE_COST}\ndestination_value = {ANNOUNCE_COST}\n")
}

struct RustNode {
    transport: Transport,
    destination: Arc<TokioMutex<SingleInputDestination>>,
    hash: AddressHash,
    hex: String,
    announces: broadcast::Receiver<AnnounceEvent>,
}

impl RustNode {
    async fn new(label: &str) -> Self {
        Self::new_with_config(label, |_| {}).await
    }

    async fn new_with_config(label: &str, configure: impl FnOnce(&mut TransportConfig)) -> Self {
        let identity = to_transport_private_identity(&PrivateIdentity::new_from_rand(OsRng));
        let mut config = TransportConfig::new(label, &identity, false);
        config.set_stamp_policy(
            StampPolicy::python_1_6_2()
                .with_destination_cost(ANNOUNCE_COST)
                .expect("the interop announce cost is in range"),
        );
        configure(&mut config);
        let transport = Transport::new(config);
        let announces = transport.recv_announces().await;
        let destination =
            transport.add_destination(identity, DestinationName::new(APP_NAME, ASPECT)).await;
        let hash = {
            let mut destination = destination.lock().await;
            destination.set_link_cost(LINK_COST).expect("the interop link cost is a number");
            destination.desc.address_hash
        };
        Self { transport, destination, hash, hex: hex::encode(hash.as_slice()), announces }
    }

    async fn attach(&self, rnsd: &Rnsd16, topology: Topology, mtu: Option<usize>) {
        match topology {
            Topology::LocalClient => {
                let mut options = SharedInstanceOptions::default().with_first_connect_timeout(STEP);
                if let Some(mtu) = mtu {
                    options = options.with_mtu(mtu);
                }
                self.transport
                    .attach_shared_instance(
                        SharedInstanceEndpoint::Tcp(loopback(rnsd.shared_port)),
                        options,
                    )
                    .await
                    .expect("attach to the rnsd shared instance");
            }
            Topology::TcpClient => {
                let port = rnsd.tcp_port.expect("a TCP-client topology rnsd runs a TCP server");
                let mut client = TcpClient::new(format!("127.0.0.1:{port}"));
                if let Some(mtu) = mtu {
                    client = client.with_mtu(mtu);
                }
                self.transport.iface_manager().lock().await.spawn(client, TcpClient::spawn);
                // RNS/Interfaces/TCPInterface.py:664 logs each accepted client.
                rnsd.process
                    .log
                    .wait_for("rnsd accepting the Rust TCP client", STEP, |log| {
                        log.contains("Spawned new TCPClient Interface").then_some(())
                    })
                    .await;
            }
        }
    }

    /// Resolves `hash` through a path request and returns the announce that
    /// answered it.
    async fn resolve(&mut self, hash: AddressHash) -> AnnounceEvent {
        assert!(
            self.transport.await_path(&hash, STEP, None).await,
            "no path to {hash} within {STEP:?} of the path request"
        );
        let deadline = Instant::now() + STEP;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let event =
                next_event(&mut self.announces, "the announce for the resolved path", remaining, Some)
                    .await;
            if event.destination.lock().await.desc.address_hash == hash {
                return event;
            }
        }
    }

    /// Announces with `app_data` every `REANNOUNCE_GAP` until the peer
    /// reports an announce carrying it, and returns that report.
    async fn announce_until_heard(&self, peer: &Peer, app_data: &[u8]) -> Value {
        let app_data_hex = hex::encode(app_data);
        let deadline = Instant::now() + STEP;
        loop {
            self.transport
                .try_send_announce(&self.destination, Some(app_data))
                .await
                .expect("the Rust announce is sent");
            tokio::time::sleep(REANNOUNCE_GAP).await;
            let heard = peer.events("announce_received").into_iter().find(|event| {
                event["hash"] == self.hex.as_str() && event["app_data_hex"] == app_data_hex.as_str()
            });
            if let Some(heard) = heard {
                return heard;
            }
            assert!(Instant::now() < deadline, "the peer never reported the Rust announce");
        }
    }
}

async fn next_event<E: Clone, T>(
    events: &mut broadcast::Receiver<E>,
    what: &str,
    within: Duration,
    mut pick: impl FnMut(E) -> Option<T>,
) -> T {
    tokio::time::timeout(within, async {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if let Some(found) = pick(event) {
                        return found;
                    }
                }
                Err(RecvError::Lagged(skipped)) => {
                    eprintln!("receiver lagged by {skipped} events waiting for {what}")
                }
                Err(RecvError::Closed) => panic!("event channel closed waiting for {what}"),
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out after {within:?} waiting for {what}"))
}

async fn wait_link_activated(
    events: &mut broadcast::Receiver<LinkEventData>,
    what: &str,
    link_id: AddressHash,
) {
    next_event(events, what, STEP, |event| {
        (event.id == link_id && matches!(event.event, LinkEvent::Activated)).then_some(())
    })
    .await;
}

async fn wait_link_data(
    events: &mut broadcast::Receiver<LinkEventData>,
    what: &str,
    link_id: AddressHash,
    expected: &[u8],
) {
    next_event(events, what, STEP, |event| match event.event {
        LinkEvent::Data(payload) if event.id == link_id && payload.as_slice() == expected => {
            Some(())
        }
        _ => None,
    })
    .await;
}

#[derive(Default)]
struct PeerOptions<'a> {
    app_data: &'a [u8],
    dial: bool,
    send_resource_size: usize,
    request_path: &'a str,
    drop_part_requests: usize,
    link_cost: Option<f64>,
}

// A second local client of rnsd running `support/python_rns16_peer.py`;
// its JSON event lines share stdout with the RNS log.
struct Peer {
    process: Process,
    hash: AddressHash,
}

impl Peer {
    async fn spawn(rnsd: &Rnsd16, rust: &RustNode, options: PeerOptions<'_>) -> Self {
        let config_dir = rnsd.scratch.path().join("peer");
        fs::create_dir_all(&config_dir).expect("create the peer config directory");
        fs::write(config_dir.join("config"), rnsd.client_config()).expect("write the peer config");
        let paths = interop_paths();
        let mut command = Command::new(&paths.python_bin);
        command
            .arg("-u")
            .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/support/python_rns16_peer.py"))
            .arg("--config-dir")
            .arg(&config_dir)
            .args(["--app-name", APP_NAME, "--aspect", ASPECT])
            .args(["--app-data-hex", &hex::encode(options.app_data)])
            .args(["--rust-destination-hash", &rust.hex])
            .args(["--send-resource-size", &options.send_resource_size.to_string()])
            .args(["--request-path", options.request_path])
            .args(["--drop-part-requests", &options.drop_part_requests.to_string()])
            .args(["--timeout", &PEER_TIMEOUT.as_secs().to_string()])
            .env("PYTHONPATH", &paths.reticulum_py_repo);
        if options.dial {
            command.arg("--dial");
        }
        if let Some(cost) = options.link_cost {
            command.args(["--link-cost", &cost.to_string()]);
        }
        let process = Process::spawn("python peer".to_string(), &mut command);
        let ready = process
            .log
            .wait_for("the peer ready event", RNSD_START, |log| {
                peer_events(log, "ready").into_iter().next()
            })
            .await;
        let hex = ready["destination_hash"].as_str().expect("ready destination_hash");
        let hash = AddressHash::new_from_hex_string(hex).expect("peer destination hash");
        Self { process, hash }
    }

    fn events(&self, event: &str) -> Vec<Value> {
        peer_events(&self.process.log.snapshot(), event)
    }

    async fn wait_events(
        &self,
        what: &str,
        event: &str,
        count: usize,
        within: Duration,
        matches: impl Fn(&Value) -> bool,
    ) -> Vec<Value> {
        self.process
            .log
            .wait_for(what, within, |log| {
                let found: Vec<Value> =
                    peer_events(log, event).into_iter().filter(|value| matches(value)).collect();
                (found.len() >= count).then_some(found)
            })
            .await
    }

    async fn wait_event(
        &self,
        what: &str,
        event: &str,
        within: Duration,
        matches: impl Fn(&Value) -> bool,
    ) -> Value {
        self.wait_events(what, event, 1, within, matches).await.remove(0)
    }
}

fn peer_events(log: &str, event: &str) -> Vec<Value> {
    log.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|value| value["event"] == event)
        .collect()
}

/// LXMF announces a delivery destination with the msgpack pair
/// `[display_name, stamp_cost]` as its app data.
fn lxmf_app_data(display_name: &str, stamp_cost: u8) -> Vec<u8> {
    let value = rmpv::Value::Array(vec![
        rmpv::Value::Binary(display_name.as_bytes().to_vec()),
        rmpv::Value::from(stamp_cost),
    ]);
    let mut encoded = Vec::new();
    rmpv::encode::write_value(&mut encoded, &value).expect("encode LXMF app data");
    encoded
}

fn sha256_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}
