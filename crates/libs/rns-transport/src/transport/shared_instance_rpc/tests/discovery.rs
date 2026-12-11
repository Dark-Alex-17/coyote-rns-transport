use std::io::{BufRead, BufReader, Lines, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use rand_core::OsRng;
use rmpv::Value;

use super::asserts::assert_decode;
use super::paths::{answering, endpoint, request, served};
use super::*;
use crate::discovery::worker::DiscoveryClientOptions;
use crate::hash::AddressHash;
use crate::identity::PrivateIdentity;
use crate::transport::{Transport, TransportConfig};

const DISCOVERY_TYPE: &str = "rnstransport.discovery.interface";
const BLOCKED_TYPE: &str = "rnstransport.blocked.example";

/// What RNS 1.6.2 sends for `wants_destination_type(DISCOVERY_TYPE, requester=b"\xab" * 16)`,
/// packed by the pinned Python (`RNS/Reticulum.py:2415`).
const DISCOVERY_TYPE_REQUEST: &[u8] = b"\x83\xb6wants_destination_type\xd9 rnstransport.discovery.interface\
    \xa9requester\xc4\x10\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xab\xa9signature\xc0";

async fn register(server: &MockServer) -> Result<bool, RpcError> {
    let requester = AddressHash::new([0xab; 16]);
    wants_destination_type(&endpoint(server), &key(), DISCOVERY_TYPE, &requester, WAIT).await
}

#[tokio::test]
async fn the_registration_is_the_request_python_sends_and_reads_the_bool_reply() {
    for registered in [true, false] {
        let server = served(Value::from(registered)).await;
        assert_eq!(register(&server).await.expect("wants_destination_type"), registered);
        assert_eq!(request(&server.finish().await), DISCOVERY_TYPE_REQUEST);
    }
}

#[tokio::test]
async fn an_rnsd_that_does_not_serve_the_registration_is_not_served() {
    let server = MockServer::spawn(Script::Exchange {
        form: ServerForm::Modern(Digest::Sha256),
        key: key().as_bytes().to_vec(),
        answer: Answer::Correct,
        reply: Reply::Hangup,
    })
    .await;
    assert!(matches!(register(&server).await, Err(RpcError::NotServed)));
}

#[tokio::test]
async fn a_reply_that_is_not_a_bool_is_a_decode_error() {
    let server = MockServer::spawn(answering(Value::Nil)).await;
    assert_decode(&register(&server).await, "not a bool");
}

#[tokio::test]
async fn a_client_of_a_shared_instance_registers_the_discovery_type_when_discovery_starts() {
    let root = tempfile::tempdir().expect("tempdir");
    let server = served(Value::from(true)).await;
    let transport = Transport::new(TransportConfig::new(
        "discovery-shared-instance-client",
        &PrivateIdentity::new_from_rand(OsRng),
        false,
    ));
    let options = DiscoveryClientOptions::default()
        .with_storage_path(root.path())
        .with_shared_instance_rpc(endpoint(&server), key());
    transport.start_interface_discovery(options).await.expect("start");

    let observed = tokio::time::timeout(WAIT, server.finish()).await.expect("registration sent");
    let sent = rmpv::decode::read_value(&mut request(&observed)).expect("msgpack request");
    let field = |name: &str| {
        sent.as_map()
            .and_then(|map| map.iter().find(|(key, _)| key.as_str() == Some(name)))
            .map(|(_, value)| value.clone())
    };
    assert_eq!(field("wants_destination_type"), Some(Value::from(DISCOVERY_TYPE)));
    assert!(matches!(field("requester"), Some(Value::Binary(bytes)) if bytes.len() == 16));
    assert_eq!(field("signature"), Some(Value::Nil));
    assert_eq!(sent.as_map().map(Vec::len), Some(3));
    transport.stop_interface_discovery().await;
}

/// A pinned RNS 1.6.2 shared instance on loopback TCP with no interfaces and
/// `BLOCKED_TYPE` blocked. Each name read from stdin is answered with the hex
/// requesters the instance holds for that destination type.
const PYTHON_SHARED_INSTANCE: &str = r#"
import json, os, socket, sys
import RNS
configdir, key_hex, blocked = sys.argv[1], sys.argv[2], sys.argv[3]
def free_port():
    probe = socket.socket()
    probe.bind(("127.0.0.1", 0))
    port = probe.getsockname()[1]
    probe.close()
    return port
shared_port, control_port = free_port(), free_port()
with open(os.path.join(configdir, "config"), "w") as config:
    config.write(
        "[reticulum]\n"
        "  share_instance = Yes\n"
        "  shared_instance_type = tcp\n"
        f"  shared_instance_port = {shared_port}\n"
        f"  instance_control_port = {control_port}\n"
        f"  rpc_key = {key_hex}\n"
        "[logging]\n"
        "  loglevel = 2\n"
        "[interfaces]\n"
    )
reticulum = RNS.Reticulum(configdir=configdir)
RNS.Transport.blocked_destination_types[RNS.Destination.name_hash(blocked)] = [True]
print(json.dumps({"port": control_port}), flush=True)
for line in sys.stdin:
    entry = RNS.Transport.client_destination_types.get(RNS.Destination.name_hash(line.strip()))
    print(json.dumps({"requesters": [r.hex() for r in entry[1]] if entry else []}), flush=True)
"#;

struct PythonSharedInstance {
    child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    endpoint: RpcEndpoint,
    _configdir: tempfile::TempDir,
}

impl PythonSharedInstance {
    fn spawn(python_repo: &str) -> Self {
        let configdir = tempfile::tempdir().expect("python config dir");
        let python = std::env::var("LXMF_PYTHON_BIN").unwrap_or_else(|_| "python3".to_string());
        let mut child = Command::new(python)
            .arg("-c")
            .arg(PYTHON_SHARED_INSTANCE)
            .arg(configdir.path())
            .arg(hex::encode(key().as_bytes()))
            .arg(BLOCKED_TYPE)
            .env("PYTHONPATH", python_repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn the pinned Python shared instance");
        let stdin = child.stdin.take().expect("piped stdin");
        let mut lines = BufReader::new(child.stdout.take().expect("piped stdout")).lines();
        let port = Self::next_json(&mut lines)["port"]
            .as_u64()
            .and_then(|port| u16::try_from(port).ok())
            .expect("the control port line");
        let endpoint = RpcEndpoint::Tcp(std::net::SocketAddr::from(([127, 0, 0, 1], port)));
        Self { child, stdin, lines, endpoint, _configdir: configdir }
    }

    fn next_json(lines: &mut Lines<BufReader<ChildStdout>>) -> serde_json::Value {
        let line = lines.next().expect("a line from Python").expect("readable line");
        serde_json::from_str(&line).unwrap_or_else(|_| panic!("JSON line {line:?}"))
    }

    fn requesters(&mut self, full_name: &str) -> Vec<String> {
        writeln!(self.stdin, "{full_name}").expect("ask Python for the requesters");
        serde_json::from_value(Self::next_json(&mut self.lines)["requesters"].clone())
            .expect("a list of hex requesters")
    }
}

impl Drop for PythonSharedInstance {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[tokio::test]
#[ignore = "requires the pinned Python Reticulum 1.6.2 checkout at RETICULUM_PY_REPO; CI runs it in the verify.yml hil-pr step"] // TASK-086
async fn a_pinned_python_shared_instance_registers_the_requester_and_refuses_a_blocked_type() {
    const PINNED_RETICULUM: &str = "88bbf939a8e2a3b61f2504d011cfd685c9de290c";
    let python_repo = std::env::var("RETICULUM_PY_REPO")
        .expect("set RETICULUM_PY_REPO to the pinned Python Reticulum checkout");
    let revision = Command::new("git")
        .args(["-C", &python_repo, "rev-parse", "HEAD"])
        .output()
        .expect("read pinned Python Reticulum revision");
    assert!(revision.status.success(), "git rev-parse failed for {python_repo}");
    assert_eq!(String::from_utf8_lossy(&revision.stdout).trim(), PINNED_RETICULUM);

    let mut python = PythonSharedInstance::spawn(&python_repo);
    let requester = AddressHash::new([0xab; 16]);
    let registered =
        wants_destination_type(&python.endpoint, &key(), DISCOVERY_TYPE, &requester, WAIT).await;
    assert!(matches!(registered, Ok(true)), "{registered:?}");
    assert_eq!(python.requesters(DISCOVERY_TYPE), vec![hex::encode([0xab; 16])]);

    let blocked =
        wants_destination_type(&python.endpoint, &key(), BLOCKED_TYPE, &requester, WAIT).await;
    assert!(matches!(blocked, Ok(false)), "{blocked:?}");
    assert!(python.requesters(BLOCKED_TYPE).is_empty());
}
