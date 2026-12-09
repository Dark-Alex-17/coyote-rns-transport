#!/usr/bin/env python3
"""Capture shared-instance RPC replies from a real Python rnsd at a pinned revision.

Run it with an interpreter that has the reference's dependencies, pointing at the checkout:

    RETICULUM_PY_REPO=/path/to/reticulum python3 tools/scripts/capture_rnsd_rpc_replies.py

Two transport-enabled rnsd run from temporary config directories: the captured instance
listens on a TCPServerInterface and a peer dials it with a TCPClientInterface, so tunnel
synthesis fills the remote fields of the server's spawned interface. The peer publishes its
blackhole list, so its management announce of a destination with a link cost (RNS 1.6.2
`RNS/Transport.py:515-519`, `:1435-1439`) gives the captured instance a path row. This
process then attaches to the captured instance as a shared-instance client and polls until
the replies hold what the reference version is expected to report.

Each RPC call has one capture function. It sends the request the RNS client API sends, over
the client API's own connection (`Reticulum.get_rpc_client`), and keeps the reply frame's
bytes exactly as rnsd wrote them rather than re-packing the decoded value. The output is one
msgpack map from call name to that reply, spliced in byte for byte; the JSON sidecar records
the reference, the capture time, the command line and the request behind each key.
"""
import argparse
import atexit
import contextlib
import datetime
import json
import multiprocessing
import os
from pathlib import Path
import platform
import shlex
import signal
import socket
import subprocess
import sys
import tempfile
import time

REFERENCES = {
    "1.6.2": "88bbf939a8e2a3b61f2504d011cfd685c9de290c",
    "1.5.2": "ea98db4f53dcf0defc0e71a16e60d28b1229c4e6",
}
# The additive path-row and interface keys first appear in 1.6.0.
ADDITIVE_FIELDS_SINCE = (1, 6)
# Versions before this one do not read the `[stamps]` config block.
STAMPS_CONFIG_SINCE = (1, 6)
REPO = Path(__file__).resolve().parents[2]
FIXTURES = REPO / "crates/libs/test-support/fixtures"
DEFAULT_TIMEOUT = 120.0
POLL_INTERVAL = 1.0
STOP_GRACE = 5.0
# The 1.6.2 default announce stamp target of 25.0 (`RNS/Transport.py:200-201`) costs about a
# minute of single-core grinding per announce, often more; a cost of 12 keeps it instant.
STAMPS_CONFIG = "[stamps]\n  destination_cost = 12\n  destination_value = 12\n"
STOP_SIGNALS = (signal.SIGINT, signal.SIGTERM)


def exit_on_signal(signum, frame):
    sys.exit(128 + signum)


def install_stop_handlers() -> None:
    """Make SIGINT and SIGTERM unwind through the context managers, which stop rnsd and remove the temp dir."""
    for signum in STOP_SIGNALS:
        signal.signal(signum, exit_on_signal)


def load_reference(reference: Path) -> str:
    head = subprocess.check_output(["git", "-C", str(reference), "rev-parse", "HEAD"], text=True).strip()
    if head not in REFERENCES.values():
        raise ValueError(f"Reticulum checkout is at {head}, not a pinned revision")
    dirty = subprocess.check_output(["git", "-C", str(reference), "status", "--porcelain", "--", "RNS"], text=True)
    if dirty.strip():
        raise ValueError(f"reference RNS sources differ from {head}:\n{dirty}")
    sys.path.insert(0, str(reference))
    import RNS

    if Path(RNS.__file__).resolve().parent != (reference / "RNS").resolve():
        raise ValueError(f"imported RNS from {RNS.__file__}, not from {reference}")
    if REFERENCES.get(RNS.__version__) != head:
        raise ValueError(f"RNS {RNS.__version__} at {head} is not a pinned version and revision")
    return head


def free_ports(count: int) -> list:
    # Every socket stays bound until all are picked so no two picks collide.
    with contextlib.ExitStack() as stack:
        sockets = [stack.enter_context(socket.socket()) for _ in range(count)]
        for sock in sockets:
            sock.bind(("127.0.0.1", 0))
        return [sock.getsockname()[1] for sock in sockets]


def wait_for_listener(port: int, deadline: float, process: subprocess.Popen, label: str) -> None:
    while True:
        if process.poll() is not None:
            raise RuntimeError(f"{label} rnsd exited with {process.returncode} before listening on {port}")
        with contextlib.suppress(OSError), socket.create_connection(("127.0.0.1", port), timeout=1.0):
            return
        if time.monotonic() > deadline:
            raise TimeoutError(f"{label} rnsd did not listen on {port} in time")
        time.sleep(0.2)


class Rnsd:
    """One rnsd from `reference`, run from its own config directory and stopped on exit."""

    def __init__(self, reference: Path, workdir: Path, label: str, reticulum: str, interfaces: str):
        self.reference = reference
        self.label = label
        self.configdir = workdir / label
        self.configdir.mkdir()
        (self.configdir / "config").write_text(
            f"[reticulum]\n{reticulum}\n{STAMPS_CONFIG}\n[logging]\n  loglevel = 4\n\n[interfaces]\n{interfaces}"
        )
        self.log_path = workdir / f"{label}.log"
        self.process = None

    def __enter__(self):
        env = dict(os.environ, PYTHONPATH=str(self.reference), PYTHONUNBUFFERED="1")
        with open(self.log_path, "wb") as log:
            self.process = subprocess.Popen(
                [sys.executable, "-m", "RNS.Utilities.rnsd", "--config", str(self.configdir)],
                cwd=self.configdir, env=env, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT,
                start_new_session=True,
            )
        # A second signal can cut `__exit__` short; this still takes the whole group down at exit.
        atexit.register(self.kill)
        return self

    def __exit__(self, *exc):
        if self.process.poll() is None:
            self.signal_group(signal.SIGTERM)
            try:
                self.process.wait(timeout=STOP_GRACE)
            except subprocess.TimeoutExpired:
                self.kill()
        atexit.unregister(self.kill)
        return False

    def kill(self) -> None:
        if self.process.poll() is None:
            self.signal_group(signal.SIGKILL)
            self.process.wait()

    def signal_group(self, signum: int) -> None:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(self.process.pid, signum)

    def log_tail(self, lines: int = 30) -> str:
        return "\n".join(self.log_path.read_text(errors="replace").splitlines()[-lines:])


def transport_config(share_instance: bool, shared_port: int = 0, control_port: int = 0, instance_name: str = "") -> str:
    lines = ["  enable_transport = Yes", "  publish_blackhole = Yes"]
    if share_instance:
        lines += [
            "  share_instance = Yes", "  shared_instance_type = tcp", f"  instance_name = {instance_name}",
            f"  shared_instance_port = {shared_port}", f"  instance_control_port = {control_port}",
        ]
    else:
        lines.append("  share_instance = No")
    return "\n".join(lines) + "\n"


def rpc_call(reticulum, request: dict) -> bytes:
    import RNS.vendor.umsgpack as umsgpack

    connection = reticulum.get_rpc_client()
    try:
        connection.send_bytes(umsgpack.packb(request))
        return connection.recv_bytes()
    finally:
        connection.close()


def capture_path_table(reticulum) -> bytes:
    """The request `Reticulum.get_path_table()` sends with its default `max_hops`."""
    return rpc_call(reticulum, PATH_TABLE_REQUEST)


def capture_interface_stats(reticulum) -> bytes:
    """The request `Reticulum.get_interface_stats()` sends."""
    return rpc_call(reticulum, INTERFACE_STATS_REQUEST)


PATH_TABLE_REQUEST = {"get": "path_table", "max_hops": None}
INTERFACE_STATS_REQUEST = {"get": "interface_stats"}
CAPTURES = (
    ("path_table", capture_path_table, PATH_TABLE_REQUEST, "RNS.Reticulum.get_path_table"),
    ("interface_stats", capture_interface_stats, INTERFACE_STATS_REQUEST, "RNS.Reticulum.get_interface_stats"),
)


def missing_content(replies: dict, additive_fields: bool) -> list:
    """What the decoded replies still lack; empty once they are worth keeping."""
    rows = replies["path_table"]
    spawned = [
        i for i in replies["interface_stats"]["interfaces"]
        if i.get("type") == "TCPClientInterface" and i.get("parent_interface_name")
    ]
    missing = []
    if not rows:
        missing.append("a path row")
    if not spawned:
        missing.append("a spawned TCP interface")
    if additive_fields:
        if not any(row.get("lr_cost") is not None for row in rows):
            missing.append("a path row with lr_cost")
        if not any(i.get("tunnel_id") and i.get("remote_transport_id") and i.get("rem_impl") for i in spawned):
            missing.append("a spawned interface with tunnel and remote fields")
    return missing


def capture(reticulum, additive_fields: bool, deadline: float, instances: list) -> dict:
    import RNS.vendor.umsgpack as umsgpack

    while True:
        try:
            raw = {name: function(reticulum) for name, function, _, _ in CAPTURES}
            missing = missing_content({name: umsgpack.unpackb(reply) for name, reply in raw.items()}, additive_fields)
        except (ConnectionError, EOFError, multiprocessing.AuthenticationError):
            # rnsd opens the shared instance port before its RPC listener (RNS 1.6.2 `RNS/Reticulum.py:377`, `:407`),
            # so the first calls can be refused or dropped while it starts.
            missing = ["an RPC listener"]
        if not missing:
            return raw
        for instance in instances:
            if instance.process.poll() is not None:
                raise RuntimeError(f"{instance.label} rnsd exited with {instance.process.returncode}:\n{instance.log_tail()}")
        if time.monotonic() > deadline:
            logs = "\n".join(f"--- {i.label}\n{i.log_tail()}" for i in instances)
            raise TimeoutError(f"replies still lack {', '.join(missing)}\n{logs}")
        time.sleep(POLL_INTERVAL)


def splice_map(raw: dict) -> bytes:
    import RNS.vendor.umsgpack as umsgpack

    if len(raw) > 15:
        raise ValueError("more calls than a msgpack fixmap holds")
    out = bytearray([0x80 | len(raw)])
    for name, reply in raw.items():
        out += umsgpack.packb(name) + reply
    return bytes(out)


def minor_version(version: str) -> tuple:
    return tuple(int(part) for part in version.split(".")[:2])


def reproduce_command(timeout: float) -> str:
    """The command line with the checkout as a placeholder; `reference` and `reference_version` pin the sources."""
    command = [Path(sys.executable).name, str(Path(__file__).resolve().relative_to(REPO))]
    if timeout != DEFAULT_TIMEOUT:
        command += ["--timeout", str(timeout)]
    return "RETICULUM_PY_REPO=$RETICULUM_PY_REPO " + shlex.join(command)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--reticulum-repo", type=Path, default=os.environ.get("RETICULUM_PY_REPO"),
                        help="Python Reticulum checkout (default: $RETICULUM_PY_REPO)")
    parser.add_argument("--output", type=Path, help="msgpack output (default: by RNS version under the fixtures dir)")
    parser.add_argument("--sidecar", type=Path, help="JSON sidecar (default: the output with a .json suffix)")
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT)
    args = parser.parse_args()
    if args.reticulum_repo is None:
        parser.error("pass --reticulum-repo or set RETICULUM_PY_REPO")

    install_stop_handlers()
    reference = args.reticulum_repo.resolve()
    head = load_reference(reference)
    import RNS

    version = RNS.__version__
    additive_fields = minor_version(version) >= ADDITIVE_FIELDS_SINCE
    output = args.output or FIXTURES / f"rnsd_rpc_{version.replace('.', '_')}.msgpack"
    sidecar = args.sidecar or output.with_suffix(".json")
    for path in (output, sidecar):
        if not path.parent.is_dir():
            parser.error(f"{path.parent} is not a directory")
    if minor_version(version) >= STAMPS_CONFIG_SINCE:
        stamps = "with a stamps destination_cost and destination_value of 12"
    else:
        stamps = f"with a [stamps] block that RNS {version} ignores, as it has no destination_cost or destination_value"
    # RNS.Reticulum hooks SIGINT and SIGTERM to RNS.exit(), whose os._exit(0) skips every cleanup here.
    RNS.Reticulum.sigint_handler = RNS.Reticulum.sigterm_handler = staticmethod(exit_on_signal)

    shared_port, control_port, listen_port = free_ports(3)
    with tempfile.TemporaryDirectory(prefix="rnsd-rpc-capture-") as tmp:
        workdir = Path(tmp)
        server_interfaces = (
            "  [[Capture TCP Server]]\n    type = TCPServerInterface\n    enabled = yes\n"
            f"    listen_ip = 127.0.0.1\n    listen_port = {listen_port}\n"
        )
        peer_interfaces = (
            "  [[Capture TCP Client]]\n    type = TCPClientInterface\n    enabled = yes\n"
            f"    target_host = 127.0.0.1\n    target_port = {listen_port}\n"
        )
        server_config = transport_config(True, shared_port, control_port, f"capture-{os.getpid()}")
        deadline = time.monotonic() + args.timeout
        with Rnsd(reference, workdir, "captured", server_config, server_interfaces) as server:
            wait_for_listener(shared_port, deadline, server.process, server.label)
            with Rnsd(reference, workdir, "peer", transport_config(False), peer_interfaces) as peer:
                reticulum = RNS.Reticulum(configdir=str(server.configdir), loglevel=RNS.LOG_WARNING)
                install_stop_handlers()
                if not reticulum.is_connected_to_shared_instance:
                    raise RuntimeError("the capture client did not attach to the captured rnsd")
                raw = capture(reticulum, additive_fields, deadline, [server, peer])
                captured_at = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")

    output.write_bytes(splice_map(raw))
    sidecar.write_text(json.dumps({
        "reference": head,
        "reference_version": version,
        "captured_at": captured_at,
        "command": reproduce_command(args.timeout),
        "python": platform.python_version(),
        "layout": "one msgpack map from RPC call name to that call's reply, the reply bytes as rnsd sent them",
        "topology": "captured rnsd with a TCPServerInterface, dialled by a peer rnsd over TCPClientInterface; "
                    f"both run enable_transport and publish_blackhole, {stamps}",
        "parts": {name: {"request": request, "client_api": api} for name, _, request, api in CAPTURES},
    }, indent=2) + "\n")
    print(f"wrote {output} and {sidecar}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
