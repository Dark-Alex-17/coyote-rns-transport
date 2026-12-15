#!/usr/bin/env python3
"""Tests for independent interoperability evidence status semantics."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from independent_interop_support import (
    Evidence,
    ManagedProcess,
    render_markdown,
    wait_until,
)

SIGQUIT_CHILD = """
import signal, sys, time
def dump(*_):
    print("stack dump", flush=True)
    sys.exit(2)
signal.signal(signal.SIGQUIT, dump)
print("ready", flush=True)
time.sleep(30)
"""


class EvidenceTests(unittest.TestCase):
    def test_protocol_failure_records_owner_and_classification(self) -> None:
        evidence = Evidence({})

        def fail() -> None:
            raise AssertionError("wire mismatch")

        evidence.run(
            "packet",
            "left -> right",
            fail,
            failure_owner="peer",
            classification="peer_divergence",
            normative_reference="Python control PASS",
        )

        row = evidence.report()["scenarios"][0]
        self.assertEqual(row["status"], "FAIL")
        self.assertEqual(row["failure_owner"], "peer")
        self.assertEqual(row["classification"], "peer_divergence")
        self.assertEqual(row["normative_reference"], "Python control PASS")

    def test_blocked_is_not_reported_as_protocol_failure(self) -> None:
        evidence = Evidence({})
        evidence.record(
            "resource",
            "left -> right",
            "BLOCKED",
            "peer failed to build",
            classification="external_dependency",
        )

        report = evidence.report()
        self.assertEqual(report["summary"]["status"], "BLOCKED")
        self.assertEqual(report["summary"]["counts"], {"BLOCKED": 1})

    def test_unsupported_does_not_override_passing_supported_subset(self) -> None:
        metadata = {
            "peer": {"implementation": "peer", "version": "1", "revision": "abc"},
            "lxmf_rs": {"revision": "def"},
            "rns_reference": {"version": "1.4.2", "revision": "ghi"},
        }
        evidence = Evidence(metadata)
        evidence.run("announce", "bidirectional", lambda: {"verified": True})
        evidence.record(
            "channel",
            "bidirectional",
            "UNSUPPORTED",
            "peer surface unavailable",
            classification="peer_surface_unavailable",
        )

        report = evidence.report()
        self.assertEqual(report["summary"]["status"], "PASS")
        markdown = render_markdown(report)
        self.assertIn("UNSUPPORTED", markdown)
        self.assertIn("peer_surface_unavailable", markdown)

    def test_failed_since_only_sees_failures_after_the_mark(self) -> None:
        evidence = Evidence({})

        def fail() -> None:
            raise RuntimeError("timeout")

        evidence.run("early", "left -> right", fail)
        mark = len(evidence.scenarios)
        evidence.run("announce", "bidirectional", lambda: {"verified": True})
        evidence.record(
            "channel",
            "bidirectional",
            "BLOCKED",
            "dependency failed",
            classification="dependency_failed",
        )
        self.assertFalse(evidence.failed_since(mark))

        evidence.run("resource", "left -> right", fail)
        self.assertTrue(evidence.failed_since(mark))


class ManagedProcessTests(unittest.TestCase):
    def test_dump_stacks_sends_sigquit_and_waits_for_exit(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            log = Path(directory) / "child.log"
            process = ManagedProcess(
                "child", [sys.executable, "-c", SIGQUIT_CHILD], Path(directory), log
            )
            try:
                wait_until("child ready", lambda: b"ready" in log.read_bytes(), timeout=10)
                process.dump_stacks()
                self.assertEqual(process.process.poll(), 2)
            finally:
                process.stop()
            self.assertIn(b"stack dump", log.read_bytes())

    def test_dump_stacks_ignores_an_exited_process(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            process = ManagedProcess(
                "child", [sys.executable, "-c", "pass"], Path(directory), Path(directory) / "log"
            )
            process.process.wait(timeout=10)
            process.dump_stacks()
            process.stop()
            self.assertEqual(process.process.returncode, 0)


if __name__ == "__main__":
    unittest.main()
