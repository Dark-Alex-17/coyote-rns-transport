#!/usr/bin/env python3
"""Capture shared-instance RPC replies from a real Python rnsd at a pinned revision.

Run it with an interpreter that has the reference's dependencies, pointing at the checkout:

    RETICULUM_PY_REPO=/path/to/reticulum python3 tools/scripts/capture_rnsd_rpc_replies.py

Two transport-enabled rnsd run from temporary config directories: the captured instance
listens on a TCPServerInterface and a peer dials it with a TCPClientInterface, so tunnel
synthesis fills the remote fields of the server's spawned interface. The peer publishes its
blackhole list, so its management announce of a destination with a link cost (RNS 1.6.2
`RNS/Transport.py:515-519`, `:1435-1439`) gives the captured instance a path row. A third
process, this script in its announcer mode, dials the same server and announces one
destination once and another twice, so the server's announce rate table holds an unblocked
and a blocked entry. This process then attaches to the captured instance as a
shared-instance client and polls until the replies hold what the reference version is
expected to report.

Each RPC call has one capture function. It sends the request the RNS client API sends, over
the client API's own connection (`Reticulum.get_rpc_client`), and keeps the reply frame's
bytes exactly as rnsd wrote them rather than re-packing the decoded value. The output is one
msgpack map from call name to that reply, spliced in byte for byte; the JSON sidecar records
the reference and, for each key, the request behind it and when, how and from what topology
it was captured. `--merge CALL...` captures only the named calls and splices them into the
existing fixture, copying every other call's reply bytes and sidecar part unchanged.
"""
import argparse
import atexit
import collections
import contextlib
import datetime
import io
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
# With a grace of 0 the second announce inside the target blocks the destination until
# `last + target + penalty` (RNS 1.6.2 `RNS/Storage.py:94-101`, 1.5.2 `RNS/Transport.py:2318-2325`).
RATE_TARGET = 3600
RATE_CONFIG = f"    announce_rate_target = {RATE_TARGET}\n    announce_rate_grace = 0\n    announce_rate_penalty = 0\n"
# An announce emitted within the same second as the last one is not added again, so it never
# reaches the rate check: the emission time in the random hash counts whole seconds (RNS 1.6.2
# `RNS/Destination.py:350`, `RNS/Transport.py:4443-4444`).
ANNOUNCE_REPEAT_GAP = 1.5
ANNOUNCER_ONLINE_TIMEOUT = 30.0
PART_KEYS = ("captured_at", "command", "python", "topology")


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
    """One rnsd, or this script's announcer, in its own config directory, stopped on exit."""

    def __init__(self, reference: Path, workdir: Path, label: str, reticulum: str, interfaces: str,
                 announcer: bool = False):
        self.reference = reference
        self.label = label
        self.announcer = announcer
        self.configdir = workdir / label
        self.configdir.mkdir()
        (self.configdir / "config").write_text(
            f"[reticulum]\n{reticulum}\n{STAMPS_CONFIG}\n[logging]\n  loglevel = 4\n\n[interfaces]\n{interfaces}"
        )
        self.log_path = workdir / f"{label}.log"
        self.process = None

    def __enter__(self):
        env = dict(os.environ, PYTHONPATH=str(self.reference), PYTHONUNBUFFERED="1")
        if self.announcer:
            entry = [str(Path(__file__).resolve()), "--announcer"]
        else:
            entry = ["-m", "RNS.Utilities.rnsd", "--config"]
        with open(self.log_path, "wb") as log:
            self.process = subprocess.Popen(
                [sys.executable, *entry, str(self.configdir)],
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


def announce(configdir: Path) -> int:
    """The announcer mode: announce one destination once and another twice, then wait to be stopped."""
    import RNS

    RNS.Reticulum(configdir=str(configdir))
    deadline = time.monotonic() + ANNOUNCER_ONLINE_TIMEOUT
    while not any(interface.online for interface in RNS.Transport.interfaces):
        if time.monotonic() > deadline:
            raise TimeoutError("the announcer's interface did not come online")
        time.sleep(0.2)
    identity = RNS.Identity()
    unblocked = RNS.Destination(identity, RNS.Destination.IN, RNS.Destination.SINGLE, "rpc_capture", "unblocked")
    blocked = RNS.Destination(identity, RNS.Destination.IN, RNS.Destination.SINGLE, "rpc_capture", "blocked")
    unblocked.announce()
    blocked.announce()
    time.sleep(ANNOUNCE_REPEAT_GAP)
    blocked.announce()
    RNS.log(f"announced {RNS.prettyhexrep(unblocked.hash)} once and {RNS.prettyhexrep(blocked.hash)} twice")
    while True:
        time.sleep(1.0)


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


def capture_rate_table(reticulum) -> bytes:
    """The request `Reticulum.get_rate_table()` sends."""
    return rpc_call(reticulum, RATE_TABLE_REQUEST)


def path_table_missing(rows: list, additive_fields: bool) -> list:
    missing = [] if rows else ["a path row"]
    if additive_fields and not any(row.get("lr_cost") is not None for row in rows):
        missing.append("a path row with lr_cost")
    return missing


def interface_stats_missing(stats: dict, additive_fields: bool) -> list:
    spawned = [
        i for i in stats["interfaces"]
        if i.get("type") == "TCPClientInterface" and i.get("parent_interface_name")
    ]
    missing = [] if spawned else ["a spawned TCP interface"]
    if additive_fields and not any(i.get("tunnel_id") and i.get("remote_transport_id") and i.get("rem_impl")
                                   for i in spawned):
        missing.append("a spawned interface with tunnel and remote fields")
    return missing


def rate_table_missing(entries: list, additive_fields: bool) -> list:
    missing = []
    if not any(entry["blocked_until"] > entry["last"] for entry in entries):
        missing.append("a blocked rate table entry")
    # An entry that was never blocked keeps the initial 0 (RNS 1.6.2 `RNS/Storage.py:77`, 1.5.2 `RNS/Transport.py:2306`).
    if not any(entry["blocked_until"] == 0 for entry in entries):
        missing.append("an unblocked rate table entry")
    return missing


Capture = collections.namedtuple("Capture", "name function request client_api missing")
PATH_TABLE_REQUEST = {"get": "path_table", "max_hops": None}
INTERFACE_STATS_REQUEST = {"get": "interface_stats"}
RATE_TABLE_REQUEST = {"get": "rate_table"}
CAPTURES = (
    Capture("path_table", capture_path_table, PATH_TABLE_REQUEST, "RNS.Reticulum.get_path_table",
            path_table_missing),
    Capture("interface_stats", capture_interface_stats, INTERFACE_STATS_REQUEST,
            "RNS.Reticulum.get_interface_stats", interface_stats_missing),
    Capture("rate_table", capture_rate_table, RATE_TABLE_REQUEST, "RNS.Reticulum.get_rate_table",
            rate_table_missing),
)


def missing_content(capture_: Capture, reply: bytes, additive_fields: bool) -> list:
    """What one reply still lacks; a reply of an unexpected shape is not ready yet either."""
    import RNS.vendor.umsgpack as umsgpack

    try:
        return capture_.missing(umsgpack.unpackb(reply), additive_fields)
    except (umsgpack.UnpackException, KeyError, TypeError, AttributeError):
        return [f"expected reply shape for {capture_.name}"]


def capture(reticulum, captures: list, additive_fields: bool, deadline: float, instances: list) -> dict:
    while True:
        try:
            raw = {c.name: c.function(reticulum) for c in captures}
            missing = [m for c in captures for m in missing_content(c, raw[c.name], additive_fields)]
        except (ConnectionError, EOFError, multiprocessing.AuthenticationError):
            # rnsd opens the shared instance port before its RPC listener (RNS 1.6.2 `RNS/Reticulum.py:377`, `:407`),
            # so the first calls can be refused or dropped while it starts.
            missing = ["an RPC listener"]
        if not missing:
            return raw
        for instance in instances:
            if instance.process.poll() is not None:
                raise RuntimeError(f"{instance.label} exited with {instance.process.returncode}:\n{instance.log_tail()}")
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


def split_map(data: bytes) -> dict:
    """The inverse of `splice_map`: each call's reply bytes exactly as they sit in the fixture."""
    import RNS.vendor.umsgpack as umsgpack

    if not data or data[0] & 0xF0 != 0x80:
        raise ValueError("the fixture is not a msgpack fixmap")
    stream = io.BytesIO(data[1:])
    raw = {}
    for _ in range(data[0] & 0x0F):
        name = umsgpack.unpack(stream)
        start = stream.tell()
        umsgpack.unpack(stream)
        raw[name] = data[1 + start:1 + stream.tell()]
    if stream.read(1):
        raise ValueError("bytes after the fixture map")
    return raw


def merge_base(output: Path, sidecar: Path, head: str) -> tuple:
    """The existing fixture's replies and sidecar parts, each part carrying its own capture metadata."""
    meta = json.loads(sidecar.read_text())
    if meta["reference"] != head:
        raise ValueError(f"{sidecar} was captured from {meta['reference']}, not {head}")
    parts = {name: dict(part, **{key: part.get(key, meta.get(key)) for key in PART_KEYS})
             for name, part in meta["parts"].items()}
    for name, part in parts.items():
        absent = [key for key in PART_KEYS if part[key] is None]
        if absent:
            raise ValueError(f"{sidecar} records no {', '.join(absent)} for {name}")
    raw = split_map(output.read_bytes())
    if raw.keys() != parts.keys():
        raise ValueError(f"{output} holds {sorted(raw)} but {sidecar} describes {sorted(parts)}")
    return raw, parts


def write_together(files: dict) -> None:
    """Writes every file to a temp file beside it, then moves them all into place; no temp file outlives the call.

    Only the temp-file phase is all-or-nothing: a failure there leaves every target untouched, but a
    failure between the os.replace calls can leave earlier targets replaced and later ones old.
    """
    temps = []
    try:
        for path, data in files.items():
            handle, temp = tempfile.mkstemp(dir=path.parent, prefix=f".{path.name}.", suffix=".tmp")
            temps.append((Path(temp), path))
            with os.fdopen(handle, "wb") as out:
                out.write(data)
            os.chmod(temp, 0o644)
        for temp, path in temps:
            os.replace(temp, path)
    finally:
        for temp, _ in temps:
            with contextlib.suppress(FileNotFoundError):
                temp.unlink()


def minor_version(version: str) -> tuple:
    return tuple(int(part) for part in version.split(".")[:2])


def reproduce_command(timeout: float, merge: list) -> str:
    """The command line with the checkout as a placeholder; `reference` and `reference_version` pin the sources."""
    command = [Path(sys.executable).name, str(Path(__file__).resolve().relative_to(REPO))]
    if timeout != DEFAULT_TIMEOUT:
        command += ["--timeout", str(timeout)]
    if merge:
        command += ["--merge", *merge]
    return "RETICULUM_PY_REPO=$RETICULUM_PY_REPO " + shlex.join(command)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--reticulum-repo", type=Path, default=os.environ.get("RETICULUM_PY_REPO"),
                        help="Python Reticulum checkout (default: $RETICULUM_PY_REPO)")
    parser.add_argument("--output", type=Path, help="msgpack output (default: by RNS version under the fixtures dir)")
    parser.add_argument("--sidecar", type=Path, help="JSON sidecar (default: the output with a .json suffix)")
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT)
    parser.add_argument("--merge", nargs="+", metavar="CALL", choices=[c.name for c in CAPTURES],
                        help="capture only these calls and splice them into the existing output")
    parser.add_argument("--announcer", type=Path, help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.announcer is not None:
        return announce(args.announcer)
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
    merge = list(dict.fromkeys(args.merge or []))
    raw, parts = merge_base(output, sidecar, head) if merge else ({}, {})
    captures = [c for c in CAPTURES if not merge or c.name in merge]
    if minor_version(version) >= STAMPS_CONFIG_SINCE:
        stamps = "with a stamps destination_cost and destination_value of 12"
    else:
        stamps = f"with a [stamps] block that RNS {version} ignores, as it has no destination_cost or destination_value"
    # RNS.Reticulum hooks SIGINT and SIGTERM to RNS.exit(), whose os._exit(0) skips every cleanup here.
    RNS.Reticulum.sigint_handler = RNS.Reticulum.sigterm_handler = staticmethod(exit_on_signal)

    shared_port, control_port, listen_port = free_ports(3)
    rate_capture = any(c.name == "rate_table" for c in captures)
    with tempfile.TemporaryDirectory(prefix="rnsd-rpc-capture-") as tmp:
        workdir = Path(tmp)
        server_interfaces = (
            "  [[Capture TCP Server]]\n    type = TCPServerInterface\n    enabled = yes\n"
            f"    listen_ip = 127.0.0.1\n    listen_port = {listen_port}\n{RATE_CONFIG if rate_capture else ''}"
        )
        peer_interfaces = (
            "  [[Capture TCP Client]]\n    type = TCPClientInterface\n    enabled = yes\n"
            f"    target_host = 127.0.0.1\n    target_port = {listen_port}\n"
        )
        announcer_interfaces = peer_interfaces.replace("Capture TCP Client", "Announcer TCP Client")
        server_config = transport_config(True, shared_port, control_port, f"capture-{os.getpid()}")
        deadline = time.monotonic() + args.timeout
        with contextlib.ExitStack() as stack:
            server = stack.enter_context(Rnsd(reference, workdir, "captured", server_config, server_interfaces))
            wait_for_listener(shared_port, deadline, server.process, server.label)
            instances = [server, stack.enter_context(Rnsd(reference, workdir, "peer", transport_config(False),
                                                          peer_interfaces))]
            if rate_capture:
                instances.append(stack.enter_context(Rnsd(
                    reference, workdir, "announcer", "  enable_transport = No\n  share_instance = No\n",
                    announcer_interfaces, announcer=True,
                )))
            reticulum = RNS.Reticulum(configdir=str(server.configdir), loglevel=RNS.LOG_WARNING)
            install_stop_handlers()
            if not reticulum.is_connected_to_shared_instance:
                raise RuntimeError("the capture client did not attach to the captured rnsd")
            raw.update(capture(reticulum, captures, additive_fields, deadline, instances))
            captured_at = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds")

    topology = ("captured rnsd with a TCPServerInterface, dialled by a peer rnsd over TCPClientInterface; "
                f"both run enable_transport and publish_blackhole, {stamps}")
    if rate_capture:
        topology += (f"; the server interface sets announce_rate_target {RATE_TARGET}, announce_rate_grace 0 and "
                     "announce_rate_penalty 0, and an announcer without transport dials it over TCPClientInterface "
                     f"and announces one destination once and another twice, {ANNOUNCE_REPEAT_GAP} s apart")
    for c in captures:
        parts[c.name] = {
            "request": c.request, "client_api": c.client_api, "captured_at": captured_at,
            "command": reproduce_command(args.timeout, merge), "python": platform.python_version(),
            "topology": topology,
        }
    metadata = {
        "reference": head,
        "reference_version": version,
        "layout": "one msgpack map from RPC call name to that call's reply, the reply bytes as rnsd sent them",
        "parts": parts,
    }
    write_together({output: splice_map(raw), sidecar: (json.dumps(metadata, indent=2) + "\n").encode()})
    print(f"wrote {output} and {sidecar}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
