#!/usr/bin/env python3
"""Generate network stamp vectors from an immutable Reticulum 1.6.2 revision.

Every value in the fixture is computed by the pinned Python code. Stamps and keys are
found by a deterministic counter search over seed-derived candidates and accepted only
when `RNS.Stamps.stamp_valid` agrees, so `--check` regenerates the fixture byte for byte.

`--verify <json>` runs the 1.6.2 validator named by each record's `kind` on bytes written
by a Rust test and exits non-zero on the first rejection.
"""
import argparse
import contextlib
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import random
import struct
import subprocess
import sys
import tempfile
import types

REFERENCE = "88bbf939a8e2a3b61f2504d011cfd685c9de290c"
REFERENCE_VERSION = "1.6.2"
SOURCES = (
    "RNS/Cryptography/HKDF.py", "RNS/Destination.py", "RNS/Discovery.py", "RNS/Identity.py", "RNS/Link.py",
    "RNS/Packet.py", "RNS/Resource.py", "RNS/Stamps.py", "RNS/Transport.py", "RNS/_version.py",
    "RNS/vendor/umsgpack.py",
)
DEFAULT_OUTPUT = Path("crates/libs/test-support/fixtures/rns_1_6_2_stamps.json")
SEED = 162
NAMED_COSTS = (0, 12.5, 15.8, 16, 23.5, 25.0, 40, 100)
GENERATED_AT = 1765000000.0
ANNOUNCE_TIME = 1765000123.0


def load_reference(reference: Path) -> dict:
    head = subprocess.check_output(["git", "-C", str(reference), "rev-parse", "HEAD"], text=True).strip()
    if head != REFERENCE:
        raise ValueError(f"expected Reticulum {REFERENCE}, got {head}")
    sources = {}
    for source in SOURCES:
        committed = subprocess.check_output(["git", "-C", str(reference), "show", f"{REFERENCE}:{source}"])
        if (reference / source).read_bytes() != committed:
            raise ValueError(f"reference {source} differs from the pinned commit")
        sources[source] = hashlib.sha256(committed).hexdigest()
    sys.path.insert(0, str(reference))
    import RNS

    if Path(RNS.__file__).resolve().parent != (reference / "RNS").resolve():
        raise ValueError(f"imported RNS from {RNS.__file__}, not from {reference}")
    if RNS.__version__ != REFERENCE_VERSION:
        raise ValueError(f"expected RNS {REFERENCE_VERSION}, got {RNS.__version__}")
    RNS.loglevel = RNS.LOG_NONE
    return sources


def stamps_module():
    import RNS.Stamps

    return RNS.Stamps


@contextlib.contextmanager
def patched(owner, name: str, value):
    # Read the raw attribute so a staticmethod is restored as a staticmethod.
    original = vars(owner)[name]
    setattr(owner, name, value)
    try:
        yield
    finally:
        setattr(owner, name, original)


@contextlib.contextmanager
def ratchets_not_stored():
    """Remembering a ratchet persists it to storage (`RNS/Identity.py:563-578`), both when
    an announce is built (`RNS/Destination.py:356`) and when one is validated
    (`RNS/Identity.py:734`), and outside a configured Reticulum that is `/ratchets`."""
    import RNS

    with patched(RNS.Identity, "_remember_ratchet", staticmethod(lambda *_: None)):
        yield


def target_hex(target: int) -> str:
    return "unbounded" if target >= 1 << 256 else target.to_bytes(32, "big").hex()


def cost_bits(cost: float) -> str:
    return struct.pack(">d", float(cost)).hex()


def grind(material: bytes, cost: float, size: int, label: str, expand_rounds: int = 0) -> bytes:
    S = stamps_module()
    workblock = S.stamp_workblock(material, expand_rounds=expand_rounds)
    target = S.target_from_fp(S.cost_to_fp(cost))
    bound = None if target >= 1 << 256 else target.to_bytes(32, "big")
    prefix = hashlib.sha256(label.encode()).digest()[: size - 8]
    base = hashlib.sha256(workblock)
    # 64 times the expected tries for the cost; reaching it means the search is broken.
    limit = 1 << (math.ceil(max(cost, 0)) + 6)
    for counter in range(limit):
        stamp = prefix + counter.to_bytes(8, "big")
        candidate = base.copy()
        candidate.update(stamp)
        if bound is None or candidate.digest() <= bound:
            break
    else:
        raise ValueError(f"no stamp for {label} at cost {cost} within {limit} candidates")
    if not S.stamp_valid(stamp, cost, workblock):
        raise ValueError(f"ground stamp {label} rejected by RNS.Stamps.stamp_valid")
    return stamp


def stamp_vector(name: str, material: bytes, stamp: bytes, cost: float, expand_rounds: int = 0) -> dict:
    S = stamps_module()
    workblock = S.stamp_workblock(material, expand_rounds=expand_rounds)
    fp = S.cost_to_fp(cost)
    return {
        "name": name, "material": material.hex(), "expand_rounds": expand_rounds,
        "workblock_len": len(workblock), "workblock_sha256": hashlib.sha256(workblock).hexdigest(),
        "stamp": stamp.hex(), "cost": cost, "cost_bits": cost_bits(cost), "cost_fp": fp,
        "cost_bytes": S.cost_to_bytes(cost).hex(), "quantized_cost": S.quantize_cost(cost),
        "target": target_hex(S.target_from_fp(fp)), "value": S.stamp_value(workblock, stamp),
        "value_legacy": S.stamp_value_legacy(workblock, stamp),
        "valid": S.stamp_valid(stamp, cost, workblock),
    }


def stamp_vectors(rng: random.Random, extra: list) -> list:
    S = stamps_module()
    vectors = []
    for cost in NAMED_COSTS:
        for index in range(6):
            vectors.append(stamp_vector(f"named-{cost}-random-{index}", rng.randbytes(32), rng.randbytes(14), cost))
    for index in range(60):
        material = rng.randbytes(rng.choice((0, 16, 32, 48, 90)))
        stamp = rng.randbytes(rng.choice((14, 32)))
        vectors.append(stamp_vector(f"random-cost-{index}", material, stamp, round(rng.uniform(0, 30), 3)))
    for cost in (0.5, 1, 2.75, 4, 8.5, 10, 12.5, 14.2, 15.8, 16, 18.3, 20):
        material = rng.randbytes(90)
        stamp = grind(material, cost, 14, f"ground-{cost}")
        value_fp = S.cost_to_fp(S.stamp_value(material, stamp))
        for label, probe in (
            ("at-cost", cost), ("at-value", value_fp / 256), ("above-value", (value_fp + 1) / 256),
            ("below-value", (value_fp - 1) / 256), ("rounds-up-to-next", (value_fp + 0.5) / 256),
            ("rounds-down-to-value", (value_fp + 0.5) / 256 - 2 ** -40),
        ):
            vectors.append(stamp_vector(f"ground-{cost}-{label}", material, stamp, probe))
    for index, cost in enumerate((0, 1, 4, 16)):
        vectors.append(stamp_vector(f"legacy-20-random-{index}", rng.randbytes(32), rng.randbytes(32), cost, 20))
    for cost in (8, 12):
        material = rng.randbytes(32)
        stamp = grind(material, cost, 32, f"legacy-ground-{cost}", 20)
        vectors.append(stamp_vector(f"legacy-20-ground-{cost}", material, stamp, cost, 20))
        vectors.append(stamp_vector(f"legacy-20-ground-{cost}-as-unexpanded", material, stamp, cost, 0))
    vectors.append(stamp_vector("legacy-20-discovery-vector-zero-stamp", b"discovery-vector", bytes(32), 1, 20))
    material, stamp = rng.randbytes(48), rng.randbytes(14)
    for index, cost in enumerate((-1.0, -0.001, -1e9, 0.001, 0.002, 1 / 512, 1 / 512 - 2 ** -40,
                                  99.999, 100.0, 100.001, 100.5, 250, 1e300)):
        vectors.append(stamp_vector(f"clamp-{index}", material, stamp, cost))
    vectors.extend(extra)
    if len({vector["name"] for vector in vectors}) != len(vectors):
        raise ValueError("stamp vector names are not unique")
    return vectors


def product_vectors(rng: random.Random) -> list:
    import RNS

    S = stamps_module()
    products = [0, 1, 2, (1 << 33) - 1, 1 << 33, (1 << 34) - 1, 1 << 34, (1 << 34) + 1, (1 << 40) + 12345,
                1 << 255, (1 << 256) - 1]
    products += [(1 << (256 - zeros)) - 1 for zeros in (1, 7, 8, 9, 63, 64, 65, 127, 200, 221, 222, 223)]
    products += [rng.getrandbits(256 - rng.randrange(0, 40)) for _ in range(24)]
    cases = [(product, 1.0) for product in products]
    for fp in (1, 255, 256, 3200, 4045, 4096, 6016, 6400, 10240, 25599, 25600):
        target = S.target_from_fp(fp)
        cases += [(target - 1, S.cost_from_fp(fp)), (target, S.cost_from_fp(fp)), (target + 1, S.cost_from_fp(fp))]
    vectors = []
    # With full_hash as the identity, Python's own value and validity code runs on a chosen
    # product, reaching mantissa paths no real SHA-256 output hits.
    with patched(RNS.Identity, "full_hash", staticmethod(lambda data: data)):
        for product, cost in cases:
            raw = product.to_bytes(32, "big")
            vectors.append({"product": raw.hex(), "value": S.stamp_value(b"", raw),
                            "value_legacy": S.stamp_value_legacy(b"", raw), "cost": cost,
                            "valid": S.stamp_valid(raw, cost, b"")})
    return vectors


def target_vectors(rng: random.Random) -> list:
    S = stamps_module()
    fps = [0, 1, 2, 127, 128, 255, 256, 257, 1000, 3200, 4045, 4096, 6016, 6400, 10240, 25599, 25600]
    fps += sorted(rng.sample(range(25601), 40))
    return [{"fp": fp, "cost": S.cost_from_fp(fp), "cost_bytes": S.fp_to_bytes(fp).hex(),
             "target": target_hex(S.target_from_fp(fp))} for fp in fps]


def seeded_identity(label: str):
    import RNS

    return RNS.Identity.from_bytes(hashlib.sha256(f"{label}-x25519".encode()).digest()
                                   + hashlib.sha256(f"{label}-ed25519".encode()).digest())


def prepare_transport() -> None:
    import RNS

    RNS.Transport.owner = types.SimpleNamespace(is_connected_to_shared_instance=False)
    RNS.Transport.identity = seeded_identity("transport")


def validate_received(raw: bytes, enforced: bool):
    """`Identity.validate_announce` on a freshly unpacked packet, with empty validation caches."""
    import RNS

    RNS.Identity.announce_valid_cache.clear()
    RNS.Identity.announce_invalid_cache.clear()
    received = RNS.Packet(None, raw)
    received.unpack()
    with patched(RNS.Transport, "STAMPS_ENFORCED", enforced), ratchets_not_stored():
        verdict = RNS.Identity.validate_announce(received, signal_stamp=True)
    return verdict, RNS.Identity.announce_valid_cache.get(received.packet_hash)


def announce_case_modes(destination, material: bytes) -> dict:
    """How each announce case is built: the patches `Destination._announce` runs under."""
    import RNS

    S = stamps_module()
    weak_stamp = grind(material, 12, RNS.Identity.STAMPLENGTH, "announce-understamped")
    if S.stamp_value(material, weak_stamp) >= RNS.Transport.DESTINATION_COST:
        raise ValueError("the understamped announce stamp meets the required cost")
    destination_module = sys.modules["RNS.Destination"]
    cost_to_bytes = destination_module.cost_to_bytes
    ratchet_prv = hashlib.sha256(b"announce-ratchet").digest()
    return {
        "stamped": [(RNS.Transport, "STAMP_DESTINATIONS", True)],
        "unstamped": [(RNS.Transport, "STAMP_DESTINATIONS", False)],
        "understamped": [(RNS.Transport, "STAMP_DESTINATIONS", True), (destination, "stamp", weak_stamp)],
        # Sets the reserved high bit of the block's last byte (`RNS/Identity.py:857`).
        "extended": [(RNS.Transport, "STAMP_DESTINATIONS", True),
                     (destination_module, "cost_to_bytes",
                      lambda cost: bytes([cost_to_bytes(cost)[0] | 0x80, cost_to_bytes(cost)[1]]))],
        # A link cost of 101, above `STAMP_COST_CAP`, with the reserved bit clear (`RNS/Identity.py:862`).
        "over-cap": [(RNS.Transport, "STAMP_DESTINATIONS", True),
                     (destination_module, "cost_to_bytes", lambda cost: bytes([0x65, cost_to_bytes(cost)[1]]))],
        # A ratchet one interval from rotation, so `rotate_ratchets` keeps it (`RNS/Destination.py:252-261`).
        "ratcheted": [(RNS.Transport, "STAMP_DESTINATIONS", True), (destination, "ratchets", [ratchet_prv]),
                      (destination, "latest_ratchet_time", ANNOUNCE_TIME)],
    }


def hex_or_none(data):
    """Hex of `data`, keeping Python's `None` and `b""` apart as `null` and `""`."""
    return None if data is None else data.hex()


def announce_vectors(extra: list) -> tuple:
    import RNS
    from RNS.vendor import umsgpack

    S = stamps_module()
    identity = seeded_identity("announce")
    destination = RNS.Destination(identity, RNS.Destination.IN, RNS.Destination.SINGLE, "rns16vectors", "announce")
    material = destination.stamp_material()
    stamp = grind(material, RNS.Transport.DESTINATION_VALUE, RNS.Identity.STAMPLENGTH, "announce")
    destination.stamp, destination.stamp_value = stamp, S.stamp_value(material, stamp)
    for cost in (RNS.Transport.DESTINATION_COST, RNS.Transport.DESTINATION_VALUE):
        extra.append(stamp_vector(f"announce-stamp-at-{cost}", material, stamp, cost))
    extra.append(stamp_vector("announce-stamp-above-value", material, stamp, destination.stamp_value + 1 / 256))
    random_blob = hashlib.sha256(b"announce-random").digest()
    modes = announce_case_modes(destination, material)
    # LXMF 0.9 announces `[display_name, stamp_cost]` as msgpack.
    lxmf_app_data = umsgpack.packb([b"rns16 vector peer", 16])
    cases = []
    with contextlib.ExitStack() as stack:
        stack.enter_context(patched(sys.modules["RNS.Destination"], "time",
                                    types.SimpleNamespace(time=lambda: ANNOUNCE_TIME)))
        stack.enter_context(patched(RNS.Identity, "get_random_hash", staticmethod(lambda: random_blob)))
        stack.enter_context(ratchets_not_stored())
        for name, app_data, mode in (("stamped", b"rns16 vector app data", "stamped"),
                                     ("stamped-no-app-data", None, "stamped"),
                                     ("unstamped", b"rns16 vector app data", "unstamped"),
                                     ("understamped", b"rns16 vector app data", "understamped"),
                                     ("extended-flag", b"rns16 vector app data", "extended"),
                                     ("lxmf-msgpack", lxmf_app_data, "stamped"),
                                     ("over-cap", b"rns16 vector app data", "over-cap"),
                                     ("ratcheted-stamped", b"rns16 vector app data", "ratcheted")):
            with contextlib.ExitStack() as mode_stack:
                for owner, attribute, value in modes[mode]:
                    mode_stack.enter_context(patched(owner, attribute, value))
                packet = destination._announce(app_data=app_data, send=False)
            packet.pack()
            verdict, _ = validate_received(packet.raw, enforced=True)
            unenforced, result = validate_received(packet.raw, enforced=False)
            if unenforced is not True:
                raise ValueError(f"RNS.Identity rejected the {name} announce without stamp enforcement")
            # Python records an absent ratchet as b"" (`RNS/Identity.py:817`); the fixture
            # writes null for it.
            cases.append({"name": name, "raw": packet.raw.hex(), "data": packet.data.hex(),
                          "app_data": hex_or_none(app_data),
                          "context_flag": packet.context_flag, "ratchet": hex_or_none(result["ratchet"] or None),
                          "python_validate_announce": verdict,
                          "python_unenforced": {
                              "app_data": hex_or_none(result["app_data"]),
                              "stamp_value": result["stamp_value"], "lr_cost": result["lr_cost"]}})
    # Sliced where Python's validate_announce reads them: the random hash after the public
    # key and name hash (`RNS/Identity.py:819`), the ext payload last (`:849`).
    data = bytes.fromhex(cases[0]["data"])
    ext = data[-RNS.Identity.EXTPAYLOADLENGTH:]
    offset = RNS.Identity.KEYSIZE // 8 + RNS.Identity.NAME_HASH_LENGTH // 8
    random_hash = data[offset:offset + 10]
    return destination, {
        "identity_private_key": identity.get_private_key().hex(), "public_key": identity.get_public_key().hex(),
        "destination_hash": destination.hash.hex(), "name_hash": destination.name_hash.hex(),
        "app_name": "rns16vectors", "aspects": ["announce"], "random_hash": random_hash.hex(),
        "stamp_material": material.hex(), "stamp": stamp.hex(), "stamp_value": destination.stamp_value,
        "emit_value": RNS.Transport.DESTINATION_VALUE, "required_cost": RNS.Transport.DESTINATION_COST,
        "lr_cost": destination.get_link_cost(), "ext": ext.hex(), "cases": cases,
    }


def path_request_vectors(extra: list, answering) -> dict:
    import RNS

    T = RNS.Transport
    destination_hash = hashlib.sha256(b"path-request-destination").digest()[:16]
    stamped_tag = hashlib.sha256(b"path-request-tag").digest()[:16]
    unstamped_tag = hashlib.sha256(b"path-request-tag-unstamped").digest()[:16]
    material = T.pr_stamp_material(destination_hash, stamped_tag)
    stamp = grind(material, T.PR_VALUE, RNS.Identity.STAMPLENGTH, "path-request")
    extra.append(stamp_vector("path-request-stamp-at-pr-cost", material, stamp, T.PR_COST))
    sent = []
    with patched(RNS.Packet, "send", lambda packet: sent.append(packet) or packet.pack()):
        T.pr_stamp_cache[material] = stamp
        T.request_path(destination_hash, tag=stamped_tag)
        with patched(T, "STAMP_PRS", False):
            T.request_path(destination_hash, tag=unstamped_tag)
    forms = [{"length": len(packet.data), "data": packet.data.hex(), "raw": packet.raw.hex()} for packet in sent]
    legacy = destination_hash + unstamped_tag
    forms.append({"length": len(legacy), "data": legacy.hex(), "raw": None})
    for form in forms:
        parsed = T.parse_path_request(bytes.fromhex(form["data"]))
        ext = parsed[3]
        form["parsed_transport_id"] = parsed[1].hex() if parsed[1] else None
        form["parsed_tag"] = parsed[2].hex()
        form["stamp_valid"] = bool(ext) and T.validate_pr_stamp(ext[T.PR_EXT_HEADERLENGTH:], destination_hash, parsed[2])
    return {
        "destination_hash": destination_hash.hex(), "transport_id": T.identity.hash.hex(),
        "tag": stamped_tag.hex(), "stamp_material": material.hex(), "stamp": stamp.hex(),
        "stamp_value": stamps_module().stamp_value(material, stamp), "emit_value": T.PR_VALUE,
        "required_cost": T.PR_COST, "forms": forms, "answerable": answerable_path_request(answering),
    }


def answerable_path_request(destination) -> dict:
    """A stamped request for the announce fixture's destination, which a node holding that
    identity answers. Its stamp stays out of `stamps`, whose count the crate CHANGELOG states."""
    import RNS

    T = RNS.Transport
    tag = hashlib.sha256(b"path-request-tag-answerable").digest()[:16]
    material = T.pr_stamp_material(destination.hash, tag)
    stamp = grind(material, T.PR_VALUE, RNS.Identity.STAMPLENGTH, "path-request-answerable")
    sent = []
    with patched(RNS.Packet, "send", lambda packet: sent.append(packet) or packet.pack()):
        T.pr_stamp_cache[material] = stamp
        T.request_path(destination.hash, tag=tag)
    packet = sent[0]
    parsed = T.parse_path_request(packet.data)
    if len(packet.data) != T.PR_STAMPED_LENGTH or not T.validate_pr_stamp(stamp, destination.hash, parsed[2]):
        raise ValueError("the answerable path request is not a valid stamped request")
    return {
        "destination_hash": destination.hash.hex(), "tag": tag.hex(), "stamp": stamp.hex(),
        "stamp_value": stamps_module().stamp_value(material, stamp), "length": len(packet.data),
        "data": packet.data.hex(), "raw": packet.raw.hex(), "parsed_tag": parsed[2].hex(),
    }


def link_request_vectors(extra: list) -> dict:
    import RNS

    S = stamps_module()
    owner = RNS.Destination(seeded_identity("link"), RNS.Destination.IN, RNS.Destination.SINGLE, "rns16vectors", "link")
    signing_private = hashlib.sha256(b"link-request-ed25519").digest()
    signing_public = RNS.Cryptography.Ed25519PrivateKey.from_private_bytes(signing_private).public_key().public_bytes()
    material = owner.hash + signing_public
    cost = owner.get_link_cost()
    target = S.target_from_fp(S.cost_to_fp(cost))
    if target >= 1 << 256:
        raise ValueError(f"link cost {cost} admits every key, so no understamped key exists")
    target = target.to_bytes(32, "big")
    keys = {}
    counter = 0
    while "valid" not in keys:
        private = hashlib.sha256(b"link-request-x25519" + counter.to_bytes(8, "big")).digest()
        public = RNS.Cryptography.X25519PrivateKey.from_private_bytes(private).public_key().public_bytes()
        accepted = hashlib.sha256(material + public).digest() <= target
        keys.setdefault("valid" if accepted else "understamped", (private, public))
        counter += 1
    mtu_bytes = RNS.Link.signalling_bytes(RNS.Reticulum.MTU, RNS.Link.MODE_DEFAULT)
    cases = []
    for name, (private, public) in sorted(keys.items()):
        # The check Link.validate_request applies (RNS/Link.py:189-198).
        value = S.stamp_value(material, public)
        valid = S.stamp_valid(public, cost, material)
        extra.append(stamp_vector(f"link-request-key-{name}", material, public, cost))
        cases.append({"name": name, "x25519_private_key": private.hex(), "x25519_public_key": public.hex(),
                      "request_data": (public + signing_public).hex(),
                      "request_data_with_mtu": (public + signing_public + mtu_bytes).hex(),
                      "value": value, "valid": valid})
    if [case["valid"] for case in cases] != [False, True]:
        raise ValueError("link request key search did not yield one understamped and one valid key")
    return {
        "destination_hash": owner.hash.hex(), "identity_private_key": owner.identity.get_private_key().hex(),
        "ed25519_private_key": signing_private.hex(), "ed25519_public_key": signing_public.hex(),
        "stamp_material": material.hex(), "cost": cost, "mtu": RNS.Reticulum.MTU, "cases": cases,
    }


def dstamp_vector(destination, announce: dict) -> dict:
    import RNS

    S = stamps_module()
    stamp = bytes.fromhex(announce["stamp"])
    with tempfile.TemporaryDirectory() as storage, contextlib.ExitStack() as stack:
        stack.enter_context(patched(RNS.Reticulum, "storagepath", storage))
        stack.enter_context(patched(S, "time", types.SimpleNamespace(time=lambda: GENERATED_AT)))
        if not S.store_destination_stamp(destination.hash, stamp, announce["stamp_value"]):
            raise ValueError("RNS.Stamps.store_destination_stamp failed")
        path = Path(S.destination_stamp_file(destination.hash))
        data = path.read_bytes()
        loaded = S.load_destination_stamp(destination.hash, destination.stamp_material(),
                                          RNS.Transport.DESTINATION_COST)
    if loaded is None or loaded[0] != stamp:
        raise ValueError("RNS.Stamps.load_destination_stamp rejected its own file")
    return {"destination_hash": destination.hash.hex(), "file_name": path.name, "file": data.hex(),
            "stamp": stamp.hex(), "value": announce["stamp_value"], "generated": GENERATED_AT,
            "loaded_value": loaded[1]}


class DeterministicStamper:
    """`RNS.Stamps` with `generate_stamp` replaced by the seeded counter search."""

    def __init__(self, label: str):
        self.label = label

    def __getattr__(self, name):
        return getattr(stamps_module(), name)

    def generate_stamp(self, material, stamp_cost, expand_rounds=0, **_):
        S = stamps_module()
        stamp = grind(material, stamp_cost, S.STAMP_SIZE, self.label, expand_rounds)
        return stamp, S.stamp_value(S.stamp_workblock(material, expand_rounds=expand_rounds), stamp)


def discovery_interface(encrypt: bool, interface_type: str = "BackboneInterface", name: str = "rns16 vector backbone",
                        reachable_on: str = "relay.example", port: int = 4242):
    interface = type(interface_type, (), {})()
    interface.__dict__.update({
        "discovery_stamp_value": None, "discovery_location": None, "destination_cost": 23.5, "pr_cost": 15.8,
        "discovery_name": name, "discovery_latitude": 44.5, "discovery_longitude": -63.5,
        "discovery_height": 12.0, "discovery_lxmf_address": None, "reachable_on": reachable_on,
        "bind_port": port, "kiss_framing": False, "discovery_publish_ifac": False, "discovery_encrypt": encrypt,
    })
    return interface


def discovery_announce_packets(network_identity) -> dict:
    """Full announces of the discovery destination as `InterfaceAnnouncer.job` emits them
    (`RNS/Discovery.py:91-120`), announced by the network identity with its stamped ext
    block (`RNS/Destination.py:366-375`), once plain and once encrypted for the network
    identity (`RNS/Discovery.py:247-253`). The ephemeral key and IV of the encryption and
    the random hash of each announce are seeded so `--check` reproduces them. Each case
    carries the record `InterfaceAnnounceHandler` builds from the app data Python's
    `validate_announce` hands it, with the network identity set for decryption."""
    import RNS
    import RNS.Discovery as D

    S = stamps_module()
    owner = types.SimpleNamespace(has_network_identity=lambda: True, network_identity=network_identity,
                                  identity=network_identity, interfaces=[])
    announcer = D.InterfaceAnnouncer(owner)
    # The label of the unexpanded format, so the plain app data equals that payload.
    announcer.stamper = DeterministicStamper("discovery-unexpanded")
    destination = announcer.discovery_destination
    material = destination.stamp_material()
    stamp = grind(material, RNS.Transport.DESTINATION_VALUE, RNS.Identity.STAMPLENGTH, "discovery-announce")
    destination.stamp, destination.stamp_value = stamp, S.stamp_value(material, stamp)
    real_x25519 = RNS.Cryptography.X25519PrivateKey
    ephemeral = real_x25519.from_private_bytes(hashlib.sha256(b"discovery-encrypt-ephemeral").digest())
    iv = hashlib.sha256(b"discovery-encrypt-iv").digest()
    cases = []
    for name, encrypt in (("plain", False), ("encrypted", True)):
        with contextlib.ExitStack() as stack:
            stack.enter_context(patched(RNS.Reticulum, "transport_enabled", staticmethod(lambda: True)))
            stack.enter_context(patched(sys.modules["RNS.Identity"], "X25519PrivateKey", types.SimpleNamespace(
                generate=lambda: ephemeral, from_private_bytes=real_x25519.from_private_bytes)))
            stack.enter_context(patched(sys.modules["RNS.Cryptography.Token"], "os",
                                        types.SimpleNamespace(urandom=lambda size: iv[:size])))
            app_data = announcer.get_interface_announce_data(discovery_interface(encrypt))
        random_blob = hashlib.sha256(f"discovery-announce-random-{name}".encode()).digest()
        with contextlib.ExitStack() as stack:
            stack.enter_context(patched(sys.modules["RNS.Destination"], "time",
                                        types.SimpleNamespace(time=lambda: ANNOUNCE_TIME)))
            stack.enter_context(patched(RNS.Identity, "get_random_hash", staticmethod(lambda: random_blob)))
            stack.enter_context(ratchets_not_stored())
            packet = destination._announce(app_data=app_data, send=False)
        packet.pack()
        verdict, result = validate_received(packet.raw, enforced=True)
        if verdict is not True or result is None:
            raise ValueError(f"RNS.Identity rejected the {name} discovery announce")
        received = []
        handler = D.InterfaceAnnounceHandler(callback=received.append)
        with contextlib.ExitStack() as stack:
            stack.enter_context(patched(RNS.Transport, "network_identity", network_identity))
            stack.enter_context(patched(RNS.Reticulum, "interface_discovery_sources", staticmethod(lambda: [])))
            stack.enter_context(patched(RNS.Transport, "hops_to", staticmethod(lambda destination_hash: 1)))
            handler.received_announce(destination.hash, network_identity, result["app_data"])
        if len(received) != 1:
            raise ValueError(f"RNS.Discovery rejected the {name} discovery announce")
        info = received[0]
        record = {key: info[key] for key in ("type", "transport", "name", "value", "transport_id", "network_id",
                                             "dst_cost", "pr_cost", "hops", "latitude", "longitude", "height",
                                             "reachable_on", "port", "impl_name", "version")}
        record["discovery_hash"] = info["discovery_hash"].hex()
        record["stamp"] = info["stamp"].hex()
        cases.append({"name": name, "encrypted": encrypt, "raw": packet.raw.hex(), "app_data": app_data.hex(),
                      "python_validate_announce": verdict, "record": record})
    return {
        "app_name": D.APP_NAME, "aspects": ["discovery", "interface"],
        "network_identity_private_key": network_identity.get_private_key().hex(),
        "network_identity_hash": network_identity.hash.hex(), "destination_hash": destination.hash.hex(),
        "name_hash": destination.name_hash.hex(), "stamp": stamp.hex(), "stamp_value": destination.stamp_value,
        "required_value": handler.required_value, "cases": cases,
    }


def discovery_vectors() -> dict:
    import RNS
    import RNS.Discovery as D

    S = stamps_module()
    interface = discovery_interface(encrypt=False)
    network_identity = seeded_identity("discovery-network")
    formats = {}
    with contextlib.ExitStack() as stack:
        stack.enter_context(patched(RNS.Reticulum, "transport_enabled", staticmethod(lambda: True)))
        stack.enter_context(patched(RNS.Reticulum, "interface_discovery_sources", staticmethod(lambda: [])))
        stack.enter_context(patched(RNS.Transport, "hops_to", staticmethod(lambda destination_hash: 1)))
        for name, rounds in (("unexpanded", D.InterfaceAnnouncer.WORKBLOCK_EXPAND_ROUNDS),
                             ("legacy", D.InterfaceAnnouncer.WORKBLOCK_EXPAND_ROUNDS_LEGACY)):
            announcer = object.__new__(D.InterfaceAnnouncer)
            announcer.stamper = DeterministicStamper(f"discovery-{name}")
            announcer.stamp_cache = {}
            announcer.WORKBLOCK_EXPAND_ROUNDS = rounds
            payload = announcer.get_interface_announce_data(interface)
            received = []
            handler = D.InterfaceAnnounceHandler(callback=received.append)
            handler.received_announce(bytes(16), network_identity, payload)
            if len(received) != 1:
                raise ValueError(f"RNS.Discovery rejected the {name} discovery announce")
            info = received[0]
            body = payload[1:]
            stamp, packed = body[-S.STAMP_SIZE:], body[:-S.STAMP_SIZE]
            infohash = RNS.Identity.full_hash(packed)
            formats[name] = {"expand_rounds": rounds, "payload": payload.hex(), "packed": packed.hex(),
                             "stamp": stamp.hex(), "info_hash": infohash.hex(), "value": info["value"],
                             "valid_unexpanded": S.stamp_valid(stamp, handler.required_value, infohash),
                             "transport_id": info["transport_id"], "name": info["name"],
                             "dst_cost": info["dst_cost"], "pr_cost": info["pr_cost"],
                             "impl_name": info["impl_name"], "version": info["version"]}
    return {"required_value": handler.required_value,
            "network_identity_hash": network_identity.hash.hex(), "formats": formats,
            "announce_packets": discovery_announce_packets(network_identity),
            "autoconnect": autoconnect_vectors(network_identity)}


# Loopback ports the Rust auto-connect tests listen on. `localhost`, since Python never
# auto-connects 127.0.0.1 (`RNS/Discovery.py:1006-1009`).
AUTOCONNECT_HOST = "localhost"
AUTOCONNECT_PORTS = (29162, 29163)


def autoconnect_vectors(network_identity) -> list:
    """Discovery app data for the auto-connect decision (`RNS/Discovery.py:804-848`): two
    backbones of an RNS 1.6.2 transport node, then one announce off by each criterion
    (interface type, version below `AUTOCONNECT_MIN_V`, not a transport node). Each case
    carries the record `InterfaceAnnounceHandler` stores and whether Python's checks
    would connect it."""
    import RNS
    import RNS.Discovery as D

    first, second = AUTOCONNECT_PORTS
    cases = (
        ("backbone", "BackboneInterface", first, D.RNS_VERSION, True),
        ("second-backbone", "BackboneInterface", second, D.RNS_VERSION, True),
        ("tcp-server", "TCPServerInterface", first, D.RNS_VERSION, True),
        ("version-1.6.0", "BackboneInterface", first, "1.6.0", True),
        ("not-transport", "BackboneInterface", first, D.RNS_VERSION, False),
    )
    discovery = object.__new__(D.InterfaceDiscovery)
    vectors = []
    for name, interface_type, port, version, transport in cases:
        interface = discovery_interface(False, interface_type, f"autoconnect {name}", AUTOCONNECT_HOST, port)
        announcer = object.__new__(D.InterfaceAnnouncer)
        announcer.stamper = DeterministicStamper(f"discovery-autoconnect-{name}")
        announcer.stamp_cache = {}
        received = []
        with contextlib.ExitStack() as stack:
            stack.enter_context(patched(RNS.Reticulum, "transport_enabled", staticmethod(lambda: transport)))
            stack.enter_context(patched(D, "RNS_VERSION", version))
            stack.enter_context(patched(RNS.Reticulum, "interface_discovery_sources", staticmethod(lambda: [])))
            stack.enter_context(patched(RNS.Reticulum, "should_autoconnect_unverified_implementations",
                                        staticmethod(lambda: False)))
            stack.enter_context(patched(RNS.Transport, "hops_to", staticmethod(lambda destination_hash: 1)))
            app_data = announcer.get_interface_announce_data(interface)
            D.InterfaceAnnounceHandler(callback=received.append).received_announce(
                bytes(16), network_identity, app_data)
            if len(received) != 1:
                raise ValueError(f"RNS.Discovery rejected the {name} auto-connect announce")
            info = received[0]
            costs_ok = (RNS.Stamps.quantize_cost(info["dst_cost"]) <= RNS.Stamps.quantize_cost(
                RNS.Transport.DESTINATION_VALUE) and RNS.Stamps.quantize_cost(info["pr_cost"]) <=
                RNS.Stamps.quantize_cost(RNS.Transport.PR_VALUE))
            connects = (info["type"] in D.InterfaceDiscovery.AUTOCONNECT_TYPES
                        and discovery.autoconnect_qualified(info) and costs_ok
                        and not D.is_invalid_ip_address(info["reachable_on"]))
        record = {key: info[key] for key in ("type", "transport", "name", "reachable_on", "port", "impl_name",
                                             "version")}
        vectors.append({"name": name, "app_data": app_data.hex(), "record": record, "python_connects": connects})
    return vectors


def resource_request_vector() -> dict:
    import RNS

    resource = object.__new__(RNS.Resource)
    resource.__dict__.update(status=RNS.Resource.TRANSFERRING, receiving_part=False, waiting_for_hmu=False,
                             hashmap=[None] * 4, hash=hashlib.sha256(b"resource-hash").digest(), link=None,
                             ensure_link=lambda: False)
    captured = []

    class CapturedPacket:
        RESOURCE_REQ = RNS.Packet.RESOURCE_REQ

        def __init__(self, link, data, context=None, **_):
            captured.append((data, context))

    with patched(RNS, "Packet", CapturedPacket):
        resource.request_next()
    if len(captured) != 1:
        raise ValueError("RNS.Resource.request_next built no request")
    data, context = captured[0]
    return {"resource_hash": resource.hash.hex(), "request_data": data.hex(), "context": context,
            "hashmap_is_empty": RNS.Resource.HASHMAP_IS_EMPTY}


def request_interop_vector() -> dict:
    """A request stamped with an integer `requested_at`, as Reticulum-Go sends it, and the
    id Python gives the same request as a resource (`RNS/Link.py:1002`). The float-stamped
    twin is what a receiver re-encoding the decoded frame would hash instead."""
    import RNS
    from RNS.vendor import umsgpack

    path = "/echo"
    path_hash = RNS.Identity.truncated_hash(path.encode("utf-8"))
    data = "int stamped"
    requested_at = 1700000000
    packed = umsgpack.packb([requested_at, path_hash, data])
    float_packed = umsgpack.packb([float(requested_at), path_hash, data])
    unpacked = umsgpack.unpackb(packed)
    if unpacked != [requested_at, path_hash, data] or type(unpacked[0]) is not int:
        raise ValueError("umsgpack did not round trip the int-stamped request")
    request_id = RNS.Identity.truncated_hash(packed)
    float_request_id = RNS.Identity.truncated_hash(float_packed)
    if request_id == float_request_id:
        raise ValueError("the int and float stamped requests share an id")
    return {"path": path, "path_hash": path_hash.hex(), "data": data, "requested_at": requested_at,
            "packed": packed.hex(), "request_id": request_id.hex(),
            "float_packed": float_packed.hex(), "float_request_id": float_request_id.hex()}


def resource_hashmap_vector() -> dict:
    """Python's fixed hashmap stride (`RNS/Resource.py:1279-1280`), and the smallest link
    MTU on which it can send an update of one full segment, which `RNS.Packet.pack`
    refuses on any link it does not fit (`RNS/Packet.py:245`)."""
    import RNS
    from RNS.vendor import umsgpack

    token = RNS.Cryptography.Token(bytes(range(64)))

    class StubLink:
        type = RNS.Destination.LINK
        hash = bytes(RNS.Reticulum.TRUNCATED_HASHLENGTH // 8)

        def __init__(self, mtu: int):
            self.mtu = mtu

        def encrypt(self, data: bytes) -> bytes:
            return token.encrypt(data)

    hashmap_max_len = RNS.ResourceAdvertisement.HASHMAP_MAX_LEN
    update = bytes(RNS.Identity.HASHLENGTH // 8) + umsgpack.packb([0, bytes(hashmap_max_len * RNS.Resource.MAPHASH_LEN)])

    def packed_len(mtu: int):
        packet = RNS.Packet(StubLink(mtu), update, context=RNS.Packet.RESOURCE_HMU)
        try:
            packet.pack()
        except IOError:
            return None
        return len(packet.raw)

    min_mtu = next(mtu for mtu in range(RNS.Reticulum.MTU + 1) if packed_len(mtu) is not None)
    return {"hashmap_max_len": hashmap_max_len, "full_update_plaintext_len": len(update),
            "full_update_packet_len": packed_len(min_mtu), "full_update_min_mtu": min_mtu}


def generate(reference: Path) -> dict:
    sources = load_reference(reference)
    prepare_transport()
    rng = random.Random(SEED)
    extra = []
    destination, announce = announce_vectors(extra)
    path_request = path_request_vectors(extra, destination)
    link_request = link_request_vectors(extra)
    return {
        "reference": REFERENCE, "reference_version": REFERENCE_VERSION, "python_version": platform.python_version(),
        "sources": sources, "seed": SEED,
        "stamps": stamp_vectors(rng, extra), "products": product_vectors(rng), "targets": target_vectors(rng),
        "announce": announce, "path_request": path_request, "link_request": link_request,
        "dstamp": dstamp_vector(destination, announce), "discovery": discovery_vectors(),
        "resource_request": resource_request_vector(), "request_interop": request_interop_vector(),
        "resource_hashmap": resource_hashmap_vector(),
    }


def verify_stamp(record: dict) -> bool:
    S = stamps_module()
    params = record["params"]
    workblock = S.stamp_workblock(bytes.fromhex(params["material"]), expand_rounds=int(params.get("expand_rounds", 0)))
    return S.stamp_valid(bytes.fromhex(record["hex"]), float(params["cost"]), workblock)


def verify_announce(record: dict) -> bool:
    """Enforcing `Identity.validate_announce` on the raw announce, which must yield the
    app data and link cost in `params`: Python's stripped `app_data` (`null` for `None`)
    and recorded `lr_cost` (`RNS/Identity.py:875-879`)."""
    prepare_transport()
    params = record["params"]
    verdict, result = validate_received(bytes.fromhex(record["hex"]), enforced=True)
    if verdict is not True or result is None:
        return False
    if hex_or_none(result["app_data"]) != params["app_data"]:
        return False
    return result["lr_cost"] == float(params["lr_cost"])


def verify_dstamp(record: dict) -> bool:
    """`Stamps.load_destination_stamp` on the file bytes, placed where Python looks for the
    destination's stamp, which must load the stamp in `params`."""
    import RNS

    S = stamps_module()
    params = record["params"]
    destination_hash = bytes.fromhex(params["destination_hash"])
    with tempfile.TemporaryDirectory() as storage, patched(RNS.Reticulum, "storagepath", storage):
        Path(S.destination_stamp_file(destination_hash, create=True)).write_bytes(bytes.fromhex(record["hex"]))
        loaded = S.load_destination_stamp(destination_hash, bytes.fromhex(params["material"]),
                                          float(params["required"]))
    return loaded is not None and loaded[0] == bytes.fromhex(params["stamp"])


def verify_path_request(record: dict) -> bool:
    """`Transport.parse_path_request` on the request data, which must be the 64-byte stamped
    form with a stamp `Transport.validate_pr_stamp` accepts at `PR_COST`
    (`RNS/Transport.py:4197-4232`). `params.destination_hash` and `params.tag`, when given,
    must equal the parsed fields."""
    import RNS

    T = RNS.Transport
    params = record.get("params", {})
    data = bytes.fromhex(record["hex"])
    parsed = T.parse_path_request(data)
    if len(data) != T.PR_STAMPED_LENGTH or parsed is None:
        return False
    destination_hash, _, tag, ext = parsed
    for key, value in (("destination_hash", destination_hash), ("tag", tag)):
        if key in params and bytes.fromhex(params[key]) != value:
            return False
    return ext[0] == RNS.Identity.EXTPAYLOADMARKER and T.validate_pr_stamp(
        ext[T.PR_EXT_HEADERLENGTH:], destination_hash, tag, required_value=T.PR_COST)


def verify_link_request(record: dict) -> bool:
    """`Link.validate_request` (`RNS/Link.py:189-235`) with `LR_STAMPS_ENFORCED` on the raw
    link request packet, for the destination built from `params`, which must return a
    link. The key's stamp is checked at that destination's `get_link_cost()`. The proof,
    the watchdog, the link registration and the physical layer stats it would start on a
    running transport do nothing, and the destination is not registered, so one run can
    verify several requests to it.

    The framing and the stamp are checked first, each failure exiting with its own reason,
    since `validate_request` logs why it refused a request and returns `None`."""
    import RNS

    prepare_transport()
    params = record["params"]
    identity = RNS.Identity.from_bytes(bytes.fromhex(params["identity_private_key"]))
    with patched(RNS.Transport, "register_destination", staticmethod(lambda *_: None)):
        owner = RNS.Destination(identity, RNS.Destination.IN, RNS.Destination.SINGLE, params["app_name"],
                                *params["aspects"])
    packet = RNS.Packet(None, bytes.fromhex(record["hex"]))
    if not packet.unpack():
        raise SystemExit(f"link request packet does not unpack: {json.dumps(record)}")
    if packet.packet_type != RNS.Packet.LINKREQUEST:
        raise SystemExit(f"packet type {packet.packet_type} is not a link request: {json.dumps(record)}")
    if packet.destination_hash != owner.hash:
        raise SystemExit(f"link request to {packet.destination_hash.hex()}, not {owner.hash.hex()}: "
                         f"{json.dumps(record)}")
    data = packet.data
    if len(data) not in (RNS.Link.ECPUBSIZE, RNS.Link.ECPUBSIZE + RNS.Link.LINK_MTU_SIZE):
        raise SystemExit(f"link request data is {len(data)} bytes, not 64 or 67: {json.dumps(record)}")
    S = stamps_module()
    material = owner.hash + data[32:64]
    if not S.stamp_valid(data[:32], owner.get_link_cost(), material):
        raise SystemExit(f"insufficient link request stamp value {S.stamp_value(material, data[:32])} "
                         f"at cost {owner.get_link_cost()}: {json.dumps(record)}")
    # Set as Transport.inbound sets it before the destination receives the request (RNS/Transport.py:2966).
    packet.destination = owner
    with contextlib.ExitStack() as stack:
        stack.enter_context(patched(RNS.Transport, "LR_STAMPS_ENFORCED", True))
        stack.enter_context(patched(RNS.Transport, "register_link", staticmethod(lambda *_: None)))
        for name in ("prove", "start_watchdog", "_Link__update_phy_stats"):
            stack.enter_context(patched(RNS.Link, name, lambda *_, **__: None))
        link = RNS.Link.validate_request(owner, packet.data, packet)
    return link is not None


def verify_discovery(record: dict) -> bool:
    """`InterfaceAnnounceHandler.received_announce` (`RNS/Discovery.py:282-479`) on the
    discovery announce payload at `params.required_value`, announced by the seeded
    `discovery-network` identity one hop away, which must hand exactly one record with the
    name, transport id, costs and stamp value in `params` to its callback. The stamp must also be valid
    over the unexpanded workblock (`RNS/Discovery.py:328-333`), so the legacy 20-round
    fallback (`:335-338`) cannot pass a stamp in the old format."""
    import RNS
    import RNS.Discovery as D

    S = stamps_module()
    params = record["params"]
    payload = bytes.fromhex(record["hex"])
    required = float(params["required_value"])
    received = []
    handler = D.InterfaceAnnounceHandler(required_value=required, callback=received.append)
    with contextlib.ExitStack() as stack:
        stack.enter_context(patched(RNS.Reticulum, "interface_discovery_sources", staticmethod(lambda: [])))
        stack.enter_context(patched(RNS.Transport, "hops_to", staticmethod(lambda destination_hash: 1)))
        handler.received_announce(bytes(16), seeded_identity("discovery-network"), payload)
    if len(received) != 1:
        return False
    info = received[0]
    if any(info[key] != params[key] for key in ("name", "transport_id", "dst_cost", "pr_cost")):
        return False
    if info["value"] != float(params["value"]):
        return False
    body = payload[1:]
    stamp, packed = body[-S.STAMP_SIZE:], body[:-S.STAMP_SIZE]
    workblock = S.stamp_workblock(RNS.Identity.full_hash(packed), expand_rounds=0)
    return S.stamp_valid(stamp, required, workblock)


VALIDATORS = {"stamp": verify_stamp, "announce": verify_announce, "dstamp": verify_dstamp,
              "path_request": verify_path_request, "link_request": verify_link_request,
              "discovery": verify_discovery}


def verify(reference: Path, path: Path) -> None:
    load_reference(reference)
    records = json.loads(path.read_text())
    for record in records:
        validator = VALIDATORS.get(record.get("kind"))
        if validator is None:
            raise SystemExit(f"unknown record kind: {json.dumps(record)}")
        if not validator(record):
            raise SystemExit(f"RNS {REFERENCE_VERSION} rejected: {json.dumps(record)}")
    print(f"verify: {len(records)} records accepted by RNS {REFERENCE_VERSION}")


def main() -> None:
    if sys.version_info < (3, 9):
        raise SystemExit(f"Python 3.9 or newer (random.Random.randbytes) is required, got {platform.python_version()}")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--reference", type=Path, default=os.environ.get("RETICULUM_PY_REPO"))
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--verify", type=Path)
    args = parser.parse_args()
    if args.reference is None:
        parser.error("pass --reference or set RETICULUM_PY_REPO to the pinned Reticulum checkout")
    if args.verify is not None:
        verify(Path(args.reference), args.verify)
        return
    fixture = generate(Path(args.reference))
    if args.check:
        committed = args.output.read_text()
        # The vectors do not depend on the interpreter, so its version is carried, not compared.
        fixture["python_version"] = json.loads(committed).get("python_version")
        if committed != json.dumps(fixture, indent=2) + "\n":
            raise SystemExit("RNS 1.6.2 stamp vectors differ; regenerate and review")
    else:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(fixture, indent=2) + "\n")
    print(f"RNS 1.6.2 stamps: {len(fixture['stamps'])} stamp, {len(fixture['products'])} product and "
          f"{len(fixture['targets'])} target vectors from the pinned Python reference")


if __name__ == "__main__":
    main()
