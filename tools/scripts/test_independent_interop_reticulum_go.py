#!/usr/bin/env python3
"""Tests for the Reticulum-Go independent interop control adapter."""

from __future__ import annotations

import socket
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from independent_interop_reticulum_go import FastBufferedSocket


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


if __name__ == "__main__":
    unittest.main()
