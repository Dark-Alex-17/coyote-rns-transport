#!/usr/bin/env python3
"""Local client of a Python rnsd shared instance for the live interop tests.

Announces one destination once, reports what happens to it as one JSON
object per stdout line (each with an "event" key), and runs until stdin
closes or --timeout passes. Every link it takes part in accepts all
resources, echoes each packet it receives, and with --send-resource-size
sends a resource of that many random bytes once established. With --dial it
resolves the Rust destination and links to it, sending its own link id as
the first packet; with --request-path as well it then sends two requests on
that link, a 3-byte body that travels as a request packet and a body over
the link MDU that travels as a request Resource.
With --drop-part-requests N, a resource it sends ignores N part requests,
never two in a row, so the receiver times out N times with an answered
retry after each.

The RNS log lines the transport thread prints to the same stdout are skipped
by the Rust reader; diagnostics go to stderr.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import threading
import time

import RNS
from RNS.vendor import umsgpack

PATH_REQUEST_INTERVAL = 2.0


def emit(event: str, **fields) -> None:
    # RNS.log prints under RNS.logging_lock in two write syscalls, so the
    # report takes the same lock to keep clear of a log line.
    with RNS.logging_lock:
        sys.stdout.write(json.dumps({"event": event, **fields}) + "\n")
        sys.stdout.flush()


def log(message: str) -> None:
    print(f"python_rns16_peer: {message}", file=sys.stderr, flush=True)


def record_resource_adverts() -> None:
    # Resource.py packs the advert with an empty "m" when the hashmap would
    # not fit the link MDU (RNS/Resource.py:1375-1379); both directions report
    # the length of the hashmap the advert actually carried.
    pack = RNS.ResourceAdvertisement.pack
    unpack = RNS.ResourceAdvertisement.unpack

    def recording_pack(self, segment=0):
        packed = pack(self, segment)
        emit("advert", dir="tx", m_len=len(umsgpack.unpackb(packed)["m"]))
        return packed

    def recording_unpack(data):
        advertisement = unpack(data)
        emit("advert", dir="rx", m_len=len(advertisement.m))
        return advertisement

    RNS.ResourceAdvertisement.pack = recording_pack
    RNS.ResourceAdvertisement.unpack = staticmethod(recording_unpack)


def drop_part_requests(count: int) -> None:
    # Link hands every RESOURCE_REQ for an outgoing resource to
    # Resource.request (RNS/Link.py:1218). A request that asks for more
    # hashmap is always answered, so only a part request can stall a round.
    request = RNS.Resource.request
    lock = threading.Lock()
    state = {"dropped": 0, "answered_since_drop": 0}

    def dropping_request(self, request_data):
        with lock:
            drop = (
                state["dropped"] < count
                and state["answered_since_drop"] > 0
                and request_data[0] == RNS.Resource.HASHMAP_IS_NOT_EXHAUSTED
            )
            if drop:
                state["dropped"] += 1
                state["answered_since_drop"] = 0
            else:
                state["answered_since_drop"] += 1
            dropped = state["dropped"]
        if drop:
            emit("part_request_dropped", resource_hash=self.hash.hex(), dropped=dropped)
            return
        request(self, request_data)

    RNS.Resource.request = dropping_request


class RustAnnounceHandler:
    aspect_filter = None

    def __init__(self, rust_hash: bytes) -> None:
        self.rust_hash = rust_hash

    def received_announce(self, destination_hash, announced_identity, app_data) -> None:
        if destination_hash != self.rust_hash:
            return
        emit(
            "announce_received",
            hash=destination_hash.hex(),
            hops=RNS.Transport.hops_to(destination_hash),
            app_data_hex=(app_data or b"").hex(),
        )


class LinkPeer:
    def __init__(self, send_resource_size: int, request_path: str) -> None:
        self.send_resource_size = send_resource_size
        self.request_path = request_path

    def established(self, link, initiator: bool) -> None:
        link.set_resource_strategy(RNS.Link.ACCEPT_ALL)
        link.set_packet_callback(lambda data, packet: self.received(link, data))
        link.set_resource_concluded_callback(lambda resource: self.concluded(link, resource))
        emit(
            "link_established",
            link_id=link.link_id.hex(),
            mtu=link.get_mtu(),
            mdu=link.get_mdu(),
            initiator=initiator,
        )
        if initiator:
            RNS.Packet(link, link.link_id).send()
            if self.request_path:
                threading.Thread(target=self.send_requests, args=(link,), daemon=True).start()
        if self.send_resource_size > 0:
            threading.Thread(target=self.send_resource, args=(link,), daemon=True).start()

    def received(self, link, data: bytes) -> None:
        emit("link_data", link_id=link.link_id.hex(), data_hex=data.hex())
        RNS.Packet(link, data).send()

    def concluded(self, link, resource) -> None:
        data = resource.data.read() if resource.status == RNS.Resource.COMPLETE else b""
        emit(
            "resource_concluded",
            link_id=link.link_id.hex(),
            size=len(data),
            sha256=hashlib.sha256(data).hexdigest(),
            status=resource.status,
        )

    def send_resource(self, link) -> None:
        data = os.urandom(self.send_resource_size)
        digest = hashlib.sha256(data).hexdigest()

        def sent(resource) -> None:
            emit(
                "resource_sent",
                link_id=link.link_id.hex(),
                size=len(data),
                sha256=digest,
                status=resource.status,
            )

        RNS.Resource(data, link, callback=sent)

    def send_requests(self, link) -> None:
        path_hash = RNS.Identity.truncated_hash(self.request_path.encode("utf-8"))
        for data in (b"abc", os.urandom(link.mdu + 512)):
            # Link.request packs [time.time(), path_hash, data] and sends it
            # as a packet when it fits the link MDU, else as a Resource
            # (RNS/Link.py:598-622 at RNS 1.6.2); a float64 stamp packs to the
            # same length whatever its value.
            packed_request = umsgpack.packb([time.time(), path_hash, data])
            packed_data = umsgpack.packb(data)
            receipt = link.request(
                self.request_path,
                data=data,
                response_callback=lambda receipt: emit(
                    "response_received", request_id=receipt.request_id.hex()
                ),
            )
            if not receipt:
                emit("error", reason="request not sent")
                return
            emit(
                "request_sent",
                request_id=receipt.request_id.hex(),
                form="packet" if len(packed_request) <= link.mdu else "resource",
                data_len=len(packed_data),
                data_sha256=hashlib.sha256(packed_data).hexdigest(),
                data_head_hex=packed_data[:8].hex(),
            )


def dial(rust_hash: bytes, args, peer: LinkPeer, deadline: float) -> bool:
    last_request = 0.0
    while not RNS.Transport.has_path(rust_hash):
        now = time.time()
        if now > deadline:
            log("timed out waiting for a path to the Rust destination")
            return False
        if now - last_request >= PATH_REQUEST_INTERVAL:
            RNS.Transport.request_path(rust_hash)
            last_request = now
        time.sleep(0.05)
    identity = RNS.Identity.recall(rust_hash)
    if identity is None:
        log("Rust destination identity not recalled")
        return False
    destination = RNS.Destination(
        identity, RNS.Destination.OUT, RNS.Destination.SINGLE, args.app_name, args.aspect
    )
    if destination.hash != rust_hash:
        log(f"destination name mismatch, derived {destination.hash.hex()}")
        return False
    RNS.Link(destination, established_callback=lambda link: peer.established(link, True))
    return True


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--config-dir", required=True)
    parser.add_argument("--app-name", required=True)
    parser.add_argument("--aspect", required=True)
    parser.add_argument("--app-data-hex", default="")
    parser.add_argument("--rust-destination-hash")
    parser.add_argument("--dial", action="store_true")
    parser.add_argument("--send-resource-size", type=int, default=0)
    parser.add_argument("--request-path", default="")
    parser.add_argument("--drop-part-requests", type=int, default=0)
    parser.add_argument("--link-cost", type=float, default=None)
    parser.add_argument("--timeout", type=float, default=60.0)
    args = parser.parse_args()
    deadline = time.time() + args.timeout

    record_resource_adverts()
    if args.drop_part_requests > 0:
        drop_part_requests(args.drop_part_requests)
    reticulum = RNS.Reticulum(configdir=args.config_dir, loglevel=7)
    if not reticulum.is_connected_to_shared_instance:
        emit("error", reason="not a shared-instance client")
        return 1

    peer = LinkPeer(args.send_resource_size, args.request_path)
    destination = RNS.Destination(
        RNS.Identity(), RNS.Destination.IN, RNS.Destination.SINGLE, args.app_name, args.aspect
    )
    # A shared-instance client announces every new SINGLE destination as a
    # path response 0.25 s after registering it (RNS/Transport.py:3402-3406),
    # with the default app data (RNS/Destination.py:358-360). That announce
    # is the peer's only one: rnsd files a path response for no rebroadcast
    # (RNS/Transport.py:2722), whereas an ordinary announce would be
    # rebroadcast from a thread started after rnsd logs it
    # (RNS/Transport.py:1011-1014,1491-1493) and could reach a Rust node
    # that attaches in between.
    destination.set_default_app_data(bytes.fromhex(args.app_data_hex))
    # Announced in that path response (RNS/Destination.py:371); at cost 0
    # a request needs no stamp (RNS/Stamps.py:268-273), so the Rust node
    # sends a plain key.
    if args.link_cost is not None:
        destination.set_link_cost(args.link_cost)
    destination.set_link_established_callback(lambda link: peer.established(link, False))
    rust_hash = bytes.fromhex(args.rust_destination_hash) if args.rust_destination_hash else None
    if rust_hash is not None:
        RNS.Transport.register_announce_handler(RustAnnounceHandler(rust_hash))
    emit("ready", destination_hash=destination.hash.hex())

    if args.dial and (rust_hash is None or not dial(rust_hash, args, peer, deadline)):
        emit("error", reason="dial failed")
        return 1

    closed = threading.Event()

    def watch_stdin() -> None:
        sys.stdin.buffer.read()
        closed.set()

    threading.Thread(target=watch_stdin, daemon=True).start()
    closed.wait(max(deadline - time.time(), 0.0))
    return 0


if __name__ == "__main__":
    sys.exit(main())
