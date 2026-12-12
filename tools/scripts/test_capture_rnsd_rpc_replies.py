import json
import os
import sys
import tempfile
import time
import types
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import capture_rnsd_rpc_replies as capture


class UnpackException(Exception):
    pass


def unpackb(data: bytes):
    try:
        return json.loads(data)
    except ValueError as err:
        raise UnpackException(err) from err


def packb(value: str) -> bytes:
    """A msgpack fixstr or str8: the call names `splice_map` packs."""
    encoded = value.encode()
    if len(encoded) < 32:
        return bytes([0xA0 | len(encoded)]) + encoded
    return bytes([0xD9, len(encoded)]) + encoded


def read_exactly(stream, count: int) -> bytes:
    data = stream.read(count)
    if len(data) != count:
        raise UnpackException("truncated msgpack value")
    return data


def unpack(stream):
    """Reads one msgpack nil, fixstr, str8 or bin8 from `stream`, the kinds the fixture map tests use."""
    marker = read_exactly(stream, 1)[0]
    if marker == 0xC0:
        return None
    if marker & 0xE0 == 0xA0:
        return read_exactly(stream, marker & 0x1F).decode()
    if marker == 0xD9:
        return read_exactly(stream, read_exactly(stream, 1)[0]).decode()
    if marker == 0xC4:
        return read_exactly(stream, read_exactly(stream, 1)[0])
    raise UnpackException(f"unsupported msgpack marker {marker:#04x}")


def fake_umsgpack() -> dict:
    """Stands in for `RNS.vendor.umsgpack` with no RNS checkout: `unpackb` reads JSON replies, `packb` and `unpack` msgpack."""
    umsgpack = types.ModuleType("RNS.vendor.umsgpack")
    umsgpack.unpackb = unpackb
    umsgpack.packb = packb
    umsgpack.unpack = unpack
    umsgpack.UnpackException = UnpackException
    vendor = types.ModuleType("RNS.vendor")
    vendor.umsgpack = umsgpack
    rns = types.ModuleType("RNS")
    rns.vendor = vendor
    return {"RNS": rns, "RNS.vendor": vendor, "RNS.vendor.umsgpack": umsgpack}


def reply(value) -> bytes:
    return json.dumps(value).encode()


def capture_of(name: str, *replies: bytes) -> capture.Capture:
    known = {c.name: c for c in capture.CAPTURES}[name]
    queue = list(replies)
    return known._replace(function=lambda reticulum: queue.pop(0) if len(queue) > 1 else queue[0])


class FakeProcess:
    def __init__(self, returncode=None):
        self.returncode = returncode

    def poll(self):
        return self.returncode


class FakeInstance:
    def __init__(self, label: str, returncode=None):
        self.label = label
        self.process = FakeProcess(returncode)

    def log_tail(self) -> str:
        return f"{self.label} log tail"


READY_RATE_TABLE = [
    {"hash": "u", "last": 10.0, "rate_violations": 0, "blocked_until": 0, "timestamps": [10.0]},
    {"hash": "b", "last": 12.0, "rate_violations": 1, "blocked_until": 3612.0, "timestamps": [10.0, 12.0]},
]


class MissingContentTests(unittest.TestCase):
    def setUp(self) -> None:
        patcher = mock.patch.dict(sys.modules, fake_umsgpack())
        patcher.start()
        self.addCleanup(patcher.stop)

    def missing(self, name: str, value, additive_fields: bool = True) -> list:
        return capture.missing_content(capture_of(name, reply(value)), reply(value), additive_fields)

    def test_an_unexpected_shape_is_a_not_ready_reason(self) -> None:
        for name, value in [
            ("rate_table", None),
            ("rate_table", False),
            ("rate_table", {"hash": "b"}),
            ("rate_table", [{"hash": "b", "last": 12.0}]),
            ("rate_table", [3]),
            ("path_table", None),
            ("path_table", [3]),
            ("interface_stats", None),
            ("interface_stats", []),
            ("interface_stats", {"rxb": 0}),
            ("interface_stats", {"interfaces": None}),
            ("interface_stats", {"interfaces": [3]}),
        ]:
            with self.subTest(name=name, value=value):
                self.assertEqual(self.missing(name, value), [f"expected reply shape for {name}"])

    def test_bytes_that_do_not_decode_are_a_not_ready_reason(self) -> None:
        rate_table = capture_of("rate_table", b"\xc1")
        self.assertEqual(capture.missing_content(rate_table, b"\xc1", True), ["expected reply shape for rate_table"])

    def test_rate_table_needs_a_blocked_and_an_unblocked_entry(self) -> None:
        self.assertEqual(self.missing("rate_table", READY_RATE_TABLE), [])
        self.assertEqual(self.missing("rate_table", READY_RATE_TABLE[:1]), ["a blocked rate table entry"])
        self.assertEqual(self.missing("rate_table", READY_RATE_TABLE[1:]), ["an unblocked rate table entry"])


class CaptureLoopTests(unittest.TestCase):
    def setUp(self) -> None:
        for patcher in (mock.patch.dict(sys.modules, fake_umsgpack()), mock.patch.object(capture, "POLL_INTERVAL", 0)):
            patcher.start()
            self.addCleanup(patcher.stop)

    def test_polls_past_an_unexpected_shape_until_the_reply_is_ready(self) -> None:
        rate_table = capture_of("rate_table", reply(None), reply(READY_RATE_TABLE))
        raw = capture.capture(None, [rate_table], True, time.monotonic() + 5, [FakeInstance("captured")])
        self.assertEqual(raw, {"rate_table": reply(READY_RATE_TABLE)})

    def test_a_refused_call_keeps_polling(self) -> None:
        calls = []

        def refuse_once(reticulum):
            calls.append(None)
            if len(calls) == 1:
                raise ConnectionRefusedError
            return reply(READY_RATE_TABLE)

        rate_table = capture_of("rate_table")._replace(function=refuse_once)
        raw = capture.capture(None, [rate_table], True, time.monotonic() + 5, [FakeInstance("captured")])
        self.assertEqual((raw, len(calls)), ({"rate_table": reply(READY_RATE_TABLE)}, 2))

    def test_the_final_timeout_names_what_is_missing_and_shows_every_log_tail(self) -> None:
        rate_table = capture_of("rate_table", reply(None))
        instances = [FakeInstance("captured"), FakeInstance("peer"), FakeInstance("announcer")]
        with self.assertRaises(TimeoutError) as raised:
            capture.capture(None, [rate_table], True, time.monotonic() - 1, instances)
        message = str(raised.exception)
        self.assertIn("expected reply shape for rate_table", message)
        for label in ("captured", "peer", "announcer"):
            self.assertIn(f"--- {label}\n{label} log tail", message)

    def test_an_exited_instance_stops_the_loop_with_its_log_tail(self) -> None:
        rate_table = capture_of("rate_table", reply(None))
        instances = [FakeInstance("captured"), FakeInstance("peer", returncode=1)]
        with self.assertRaises(RuntimeError) as raised:
            capture.capture(None, [rate_table], True, time.monotonic() + 60, instances)
        self.assertEqual(str(raised.exception), "peer exited with 1:\npeer log tail")


class WriteTogetherTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)
        self.fixture = self.dir / "fixture.msgpack"
        self.sidecar = self.dir / "fixture.json"
        self.fixture.write_bytes(b"old fixture")
        self.sidecar.write_bytes(b"old sidecar")

    def entries(self) -> list:
        return sorted(path.name for path in self.dir.iterdir())

    def test_writes_both_files_and_leaves_no_temp_file(self) -> None:
        capture.write_together({self.fixture: b"new fixture", self.sidecar: b"new sidecar"})
        self.assertEqual((self.fixture.read_bytes(), self.sidecar.read_bytes()), (b"new fixture", b"new sidecar"))
        self.assertEqual(self.entries(), ["fixture.json", "fixture.msgpack"])

    def test_a_failed_second_temp_write_leaves_both_files_as_they_were(self) -> None:
        missing_dir = self.dir / "missing" / "fixture.json"
        with self.assertRaises(FileNotFoundError):
            capture.write_together({self.fixture: b"new fixture", missing_dir: b"new sidecar"})
        self.assertEqual(self.fixture.read_bytes(), b"old fixture")
        self.assertEqual(self.entries(), ["fixture.json", "fixture.msgpack"])

    def test_a_failed_second_replace_leaves_no_temp_file_and_only_the_fixture_moved(self) -> None:
        replace = os.replace
        moves = []

        def fail_second(source, destination):
            moves.append(destination)
            if len(moves) == 2:
                raise OSError("replace failed")
            replace(source, destination)

        with mock.patch.object(capture.os, "replace", fail_second), self.assertRaises(OSError):
            capture.write_together({self.fixture: b"new fixture", self.sidecar: b"new sidecar"})
        self.assertEqual((self.fixture.read_bytes(), self.sidecar.read_bytes()), (b"new fixture", b"old sidecar"))
        self.assertEqual(self.entries(), ["fixture.json", "fixture.msgpack"])


SPLICED_RAW = {"rate_table": b"\xc4\x02ab", "path_table": b"\xc0"}
SPLICED = b"\x82\xaarate_table\xc4\x02ab\xaapath_table\xc0"


class FixtureMapTests(unittest.TestCase):
    def setUp(self) -> None:
        patcher = mock.patch.dict(sys.modules, fake_umsgpack())
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_splice_and_split_round_trip_the_reply_bytes(self) -> None:
        self.assertEqual(capture.splice_map(SPLICED_RAW), SPLICED)
        self.assertEqual(capture.split_map(SPLICED), SPLICED_RAW)

    def test_split_refuses_a_fixture_that_is_not_a_fixmap(self) -> None:
        for data in (b"", b"\x90", b"\xde\x00\x01"):
            with self.subTest(data=data), self.assertRaises(ValueError) as raised:
                capture.split_map(data)
            self.assertEqual(str(raised.exception), "the fixture is not a msgpack fixmap")

    def test_split_refuses_bytes_after_the_map(self) -> None:
        with self.assertRaises(ValueError) as raised:
            capture.split_map(SPLICED + b"\xc0")
        self.assertEqual(str(raised.exception), "bytes after the fixture map")


class MergeBaseTests(unittest.TestCase):
    def setUp(self) -> None:
        patcher = mock.patch.dict(sys.modules, fake_umsgpack())
        patcher.start()
        self.addCleanup(patcher.stop)
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.output = Path(temporary.name) / "fixture.msgpack"
        self.sidecar = Path(temporary.name) / "fixture.json"
        self.output.write_bytes(SPLICED)

    def write_sidecar(self, reference: str, names) -> None:
        part = {"captured_at": "2025-01-01T00:00:00+00:00", "command": "c", "topology": "t"}
        parts = {name: part for name in names}
        self.sidecar.write_text(json.dumps({"reference": reference, "python": "3.12.0", "parts": parts}))

    def test_returns_the_replies_and_parts_with_the_sidecar_python_filled_in(self) -> None:
        self.write_sidecar("head", ["rate_table", "path_table"])
        raw, parts = capture.merge_base(self.output, self.sidecar, "head")
        self.assertEqual(raw, SPLICED_RAW)
        part = {"captured_at": "2025-01-01T00:00:00+00:00", "command": "c", "python": "3.12.0", "topology": "t"}
        self.assertEqual(parts, {"rate_table": part, "path_table": part})

    def test_a_sidecar_from_another_reference_is_rejected(self) -> None:
        self.write_sidecar("other", ["rate_table", "path_table"])
        with self.assertRaises(ValueError) as raised:
            capture.merge_base(self.output, self.sidecar, "head")
        self.assertEqual(str(raised.exception), f"{self.sidecar} was captured from other, not head")

    def test_a_sidecar_describing_other_calls_is_rejected(self) -> None:
        self.write_sidecar("head", ["rate_table"])
        with self.assertRaises(ValueError) as raised:
            capture.merge_base(self.output, self.sidecar, "head")
        message = f"{self.output} holds ['path_table', 'rate_table'] but {self.sidecar} describes ['rate_table']"
        self.assertEqual(str(raised.exception), message)

    def test_a_part_without_its_capture_metadata_is_rejected(self) -> None:
        part = {"request": {"get": "path_table"}, "captured_at": "2025-01-01T00:00:00+00:00", "command": "c"}
        self.sidecar.write_text(json.dumps({"reference": "head", "python": "3.12.0", "parts": {"path_table": part}}))
        with self.assertRaises(ValueError) as raised:
            capture.merge_base(self.output, self.sidecar, "head")
        self.assertIn("records no topology for path_table", str(raised.exception))


if __name__ == "__main__":
    unittest.main()
