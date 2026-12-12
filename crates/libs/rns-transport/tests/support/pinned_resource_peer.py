#!/usr/bin/env python3
"""A pinned RNS peer that trades one resource each way with a Rust transport.

It serves a TCPServerInterface on loopback, announces a destination until a link
arrives, sends its own resource on that link and accepts the one sent back. Every
step is one JSON object on a stdout line; RNS logs go to stderr.
"""
import argparse
import hashlib
import json
import os
import random
import sys
import threading
import time

import RNS

EVENTS = threading.Lock()


def emit(**event) -> None:
    with EVENTS:
        sys.stdout.write(json.dumps(event, sort_keys=True) + "\n")
        sys.stdout.flush()


def log_to_stderr(line: str) -> None:
    print(line, file=sys.stderr, flush=True)


def write_config(config_dir: str, port: int) -> None:
    os.makedirs(config_dir, exist_ok=True)
    with open(os.path.join(config_dir, "config"), "w") as config:
        config.write(
            "[reticulum]\n"
            "  enable_transport = No\n"
            "  share_instance = No\n"
            "  panic_on_interface_error = Yes\n"
            # A zero-value announce stamp is found at once; the default of 25 takes a
            # single core most of a minute.
            "[stamps]\n"
            "  destination_value = 0\n"
            "[interfaces]\n"
            "  [[Rust peer]]\n"
            "    type = TCPServerInterface\n"
            "    enabled = yes\n"
            "    listen_ip = 127.0.0.1\n"
            f"    listen_port = {port}\n"
        )


class Peer:
    def __init__(self, payload: bytes):
        self.payload = payload
        self.linked = threading.Event()

    def on_link(self, link) -> None:
        link.set_resource_strategy(RNS.Link.ACCEPT_ALL)
        link.set_resource_concluded_callback(self.on_received)
        emit(event="link", mtu=link.get_mtu(), mdu=link.mdu)
        self.linked.set()
        threading.Thread(target=self.send, args=(link,), daemon=True).start()

    def send(self, link) -> None:
        resource = RNS.Resource(self.payload, link, callback=self.on_sent)
        emit(event="sending", size=len(self.payload), sha256=hashlib.sha256(self.payload).hexdigest(),
             parts=resource.total_parts)

    def on_sent(self, resource) -> None:
        emit(event="sent", status=resource.status, parts=resource.total_parts)

    def on_received(self, resource) -> None:
        report = {"status": resource.status, "parts": resource.total_parts, "advert_m_len": len(resource.hashmap_raw)}
        if resource.status == RNS.Resource.COMPLETE:
            data = resource.data.read()
            report.update(size=len(data), sha256=hashlib.sha256(data).hexdigest())
        emit(event="received", **report)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config-dir", required=True)
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--resource-size", type=int, required=True)
    parser.add_argument("--announce-interval", type=float, default=0.5)
    parser.add_argument("--link-timeout", type=float, default=30.0)
    args = parser.parse_args()

    write_config(args.config_dir, args.port)
    RNS.Reticulum(configdir=args.config_dir, loglevel=RNS.LOG_DEBUG, logdest=log_to_stderr)
    destination = RNS.Destination(RNS.Identity(), RNS.Destination.IN, RNS.Destination.SINGLE, "coyote", "stride")
    # Incompressible and seeded, so the transfer spans its full part count and runs repeat.
    peer = Peer(random.Random(args.port).randbytes(args.resource_size))
    destination.set_link_established_callback(peer.on_link)
    emit(event="ready", destination=destination.hash.hex(), version=RNS.__version__,
         hashmap_max_len=RNS.ResourceAdvertisement.HASHMAP_MAX_LEN)

    deadline = time.monotonic() + args.link_timeout
    while not peer.linked.is_set() and time.monotonic() < deadline:
        destination.announce()
        peer.linked.wait(args.announce_interval)
    if not peer.linked.is_set():
        emit(event="no_link")
        return 1
    # The Rust side ends the run by closing stdin.
    sys.stdin.read()
    return 0


if __name__ == "__main__":
    sys.exit(main())
