#!/usr/bin/env python3
"""Rebuild Rust-emitted announces with the pinned Python 1.6.2 `Destination._announce`.

Each record carries the raw bytes a Rust destination emitted plus the inputs it was given.
Python rebuilds the same announce from the same identity, the same 5 random bytes and
the same 5-byte timebase (both read back from the Rust random hash, `RNS/Destination.py:350-351`),
with `Transport.STAMP_DESTINATIONS` on exactly when the record carries a stamp
(`RNS/Destination.py:368-377`). Ed25519 is deterministic, so the rebuilt packet must
equal the Rust packet byte for byte. Exits non-zero on the first mismatch.

Usage: python_rebuild_announce.py --reference <RNS 1.6.2 checkout> <records.json>
"""
import argparse
import contextlib
import json
from pathlib import Path
import sys
import types

REPO = Path(__file__).resolve().parents[5]


def reference_tools():
    """The stamp vector generator, whose reference loader and patch helpers this reuses."""
    scripts = str(REPO / "tools" / "scripts")
    if scripts not in sys.path:
        sys.path.insert(0, scripts)
    import generate_rns_1_6_2_stamp_vectors

    return generate_rns_1_6_2_stamp_vectors


def rebuild(record: dict, destinations: dict) -> bytes:
    import RNS

    raw = bytes.fromhex(record["raw"])
    received = RNS.Packet(None, raw)
    received.unpack()
    offset = RNS.Identity.KEYSIZE // 8 + RNS.Identity.NAME_HASH_LENGTH // 8
    random_hash = received.data[offset:offset + 10]
    timebase = int.from_bytes(random_hash[5:], "big")

    key = record["identity_private_key"]
    destination = destinations.get(key)
    if destination is None:
        identity = RNS.Identity.from_bytes(bytes.fromhex(key))
        destination = RNS.Destination(identity, RNS.Destination.IN, RNS.Destination.SINGLE,
                                      record["app_name"], record["aspect"])
        destinations[key] = destination
    destination.path_responses = {}
    stamp = record["stamp"]
    destination.stamp = None if stamp is None else bytes.fromhex(stamp)
    destination.set_link_cost(record["link_cost"])
    app_data = None if record["app_data"] is None else bytes.fromhex(record["app_data"])
    tag = None if record["tag"] is None else bytes.fromhex(record["tag"])

    patched = reference_tools().patched
    with contextlib.ExitStack() as stack:
        stack.enter_context(patched(sys.modules["RNS.Destination"], "time",
                                    types.SimpleNamespace(time=lambda: float(timebase))))
        stack.enter_context(patched(RNS.Identity, "get_random_hash",
                                    staticmethod(lambda: random_hash[:5] + bytes(27))))
        stack.enter_context(patched(RNS.Transport, "STAMP_DESTINATIONS", stamp is not None))
        destination._await_stamp = lambda: True
        packet = destination._announce(app_data=app_data, path_response=record["path_response"],
                                       tag=tag, send=False)
    packet.pack()
    return packet.raw


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--reference", type=Path, required=True)
    parser.add_argument("records", type=Path)
    args = parser.parse_args()
    tools = reference_tools()
    tools.load_reference(args.reference)
    tools.prepare_transport()
    records = json.loads(args.records.read_text())
    destinations = {}
    for index, record in enumerate(records):
        rebuilt = rebuild(record, destinations)
        if rebuilt.hex() != record["raw"]:
            raise SystemExit(f"record {index} ({record['name']}) differs from Python 1.6.2:\n"
                             f"  rust   {record['raw']}\n  python {rebuilt.hex()}")
    print(f"rebuild: {len(records)} records byte-identical to Python 1.6.2")


if __name__ == "__main__":
    main()
