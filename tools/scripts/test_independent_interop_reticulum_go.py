#!/usr/bin/env python3
"""Tests for the Reticulum-Go independent interop control adapter."""

from __future__ import annotations

import itertools
import socket
import sys
import tempfile
import unittest
from contextlib import ExitStack
from pathlib import Path
from typing import Any
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import independent_interop_reticulum_go
from independent_interop_reticulum_go import (
    FastBufferedSocket,
    GoStackDump,
    rust_go_rust_topology,
    two_node_session,
)
from independent_interop_support import Evidence


class ChunkSocket:
    def __init__(self, chunks: list[bytes | Exception]) -> None:
        self.chunks = list(chunks)

    def recv(self, _size: int) -> bytes:
        chunk = self.chunks.pop(0) if self.chunks else b""
        if isinstance(chunk, Exception):
            raise chunk
        return chunk


def read_frame_across_timeouts(buffered: FastBufferedSocket) -> tuple[int, bytes]:
    while True:
        try:
            return buffered.read_frame()
        except socket.timeout:
            continue


class FastBufferedSocketTests(unittest.TestCase):
    def test_reads_large_frames_without_retaining_consumed_prefixes(self) -> None:
        chunk = b"x" * (600 * 1024)
        buffered = FastBufferedSocket(ChunkSocket([chunk, chunk, chunk, chunk]), b"head")

        self.assertEqual(buffered.read_exact(4), b"head")
        self.assertEqual(buffered.read_exact(1200 * 1024), chunk + chunk)
        self.assertEqual(buffered.read_exact(1200 * 1024), chunk + chunk)
        self.assertLessEqual(len(buffered._buffer), 1200 * 1024)

    def test_read_until_preserves_following_frame_bytes(self) -> None:
        buffered = FastBufferedSocket(
            ChunkSocket([b"header\r\n", b"\r\npayload"])
        )

        self.assertEqual(buffered.read_until(b"\r\n\r\n"), b"header\r\n\r\n")
        self.assertEqual(buffered.read_exact(7), b"payload")

    def test_read_frame_keeps_header_when_payload_times_out(self) -> None:
        buffered = FastBufferedSocket(
            ChunkSocket([b"\x81\x05", socket.timeout(), b"hello\x82\x00"])
        )

        with self.assertRaises(socket.timeout):
            buffered.read_frame()
        self.assertEqual(buffered.read_frame(), (0x1, b"hello"))
        self.assertEqual(buffered.read_frame(), (0x2, b""))

    def test_read_frame_16_bit_length_split_across_timeouts(self) -> None:
        payload = bytes(range(256)) * 2
        buffered = FastBufferedSocket(
            ChunkSocket(
                [
                    b"\x81\x7e",
                    socket.timeout(),
                    b"\x02",
                    socket.timeout(),
                    b"\x00" + payload[:100],
                    socket.timeout(),
                    payload[100:] + b"\x88\x00",
                ]
            )
        )

        self.assertEqual(read_frame_across_timeouts(buffered), (0x1, payload))
        self.assertEqual(read_frame_across_timeouts(buffered), (0x8, b""))

    def test_read_frame_64_bit_length_split_across_timeouts(self) -> None:
        payload = b"z" * 70000
        buffered = FastBufferedSocket(
            ChunkSocket(
                [
                    b"\x81\x7f\x00\x00\x00",
                    socket.timeout(),
                    b"\x00\x00\x01\x11",
                    socket.timeout(),
                    b"\x70",
                    socket.timeout(),
                    payload[:40000],
                    socket.timeout(),
                    payload[40000:] + b"\x81\x01!",
                ]
            )
        )

        self.assertEqual(read_frame_across_timeouts(buffered), (0x1, payload))
        self.assertEqual(read_frame_across_timeouts(buffered), (0x1, b"!"))


def fail_scenario() -> None:
    raise AssertionError("scenario failed")


class GoStackDumpTests(unittest.TestCase):
    def test_clean_session_does_not_dump(self) -> None:
        stacks = GoStackDump(Evidence({}))
        stacks.peer = mock.Mock()

        stacks.dump_if_failed(raised=False)

        stacks.peer.dump_stacks.assert_not_called()

    def test_fail_row_recorded_before_the_session_is_ignored(self) -> None:
        evidence = Evidence({})
        evidence.run("earlier", "a -> b", fail_scenario)
        stacks = GoStackDump(evidence)
        stacks.peer = mock.Mock()

        stacks.dump_if_failed(raised=False)

        stacks.peer.dump_stacks.assert_not_called()

    def test_fail_row_and_exception_dump_once(self) -> None:
        evidence = Evidence({})
        stacks = GoStackDump(evidence)
        stacks.peer = mock.Mock()
        evidence.run("wedged", "a -> b", fail_scenario)

        stacks.dump_if_failed(raised=True)
        stacks.dump_if_failed(raised=False)

        stacks.peer.dump_stacks.assert_called_once_with()

    def test_exception_before_the_peer_starts_is_a_no_op(self) -> None:
        stacks = GoStackDump(Evidence({}))

        stacks.dump_if_failed(raised=True)


class SessionBodyError(Exception):
    pass


class GoSessionExceptionTests(unittest.TestCase):
    def run_session_body(
        self, session: Any, started: dict[str, mock.Mock], body_error: bool
    ) -> None:
        def start_process(name: str, *_args: Any) -> mock.Mock:
            started[name] = mock.Mock(name=name)
            return started[name]

        rust_probe = mock.Mock()
        rust_probe.call.return_value = {"destination_hash": "00"}
        module = independent_interop_reticulum_go
        with tempfile.TemporaryDirectory() as root_dir, ExitStack() as patches:
            for name, replacement in (
                ("ManagedProcess", mock.Mock(side_effect=start_process)),
                ("RustProbe", mock.Mock(return_value=rust_probe)),
                ("ReticulumGoControl", mock.Mock()),
                ("wait_until", mock.Mock(side_effect=lambda _label, probe, **_kw: probe())),
                ("_go_health", mock.Mock(return_value={"status": "ok"})),
                ("_go_transport_ready", mock.Mock(return_value={"interfaces": []})),
                ("free_port", mock.Mock(side_effect=itertools.count(40000))),
            ):
                patches.enter_context(mock.patch.object(module, name, replacement))
            root = Path(root_dir)
            with session(root, root, root, root / "reticulum-go", Evidence({})):
                if body_error:
                    raise SessionBodyError()

    def test_two_node_session_dumps_go_stacks_when_the_body_raises(self) -> None:
        started: dict[str, mock.Mock] = {}

        with self.assertRaises(SessionBodyError):
            self.run_session_body(two_node_session, started, body_error=True)

        started["Reticulum-Go peer"].dump_stacks.assert_called_once_with()
        started["Reticulum-Go peer"].stop.assert_called_once_with()

    def test_rust_go_rust_topology_dumps_go_stacks_when_the_body_raises(self) -> None:
        started: dict[str, mock.Mock] = {}

        with self.assertRaises(SessionBodyError):
            self.run_session_body(rust_go_rust_topology, started, body_error=True)

        started["Reticulum-Go transport B"].dump_stacks.assert_called_once_with()
        started["Reticulum-Go transport B"].stop.assert_called_once_with()

    def test_clean_session_leaves_go_stacks_alone(self) -> None:
        started: dict[str, mock.Mock] = {}

        self.run_session_body(two_node_session, started, body_error=False)

        started["Reticulum-Go peer"].dump_stacks.assert_not_called()
        started["Reticulum-Go peer"].stop.assert_called_once_with()


if __name__ == "__main__":
    unittest.main()
