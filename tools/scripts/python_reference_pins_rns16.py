#!/usr/bin/env python3
"""Grep-derived mirrors of the Python Reticulum 1.6 client-compat pin."""

from __future__ import annotations

import bisect
import re
import subprocess
from pathlib import Path
from typing import Callable


STAMPS_FIXTURE = "crates/libs/test-support/fixtures/rns_1_6_2_stamps.json"
PROXIMITY = "commit beside a 1.6 version"
PROXIMITY_LINES = 2
REQUIRED_MIRRORS = {
    "tools/interop/independent-implementations.toml": PROXIMITY,
    ".github/workflows/verify.yml": "PYTHON_RETICULUM_RNS16_REF",
    STAMPS_FIXTURE: '"reference"',
}
# Release ledgers record what was checked against the pin at the time, so a pin
# move must not rewrite them; this module's self-test fixtures are stale on purpose.
EXEMPT_NAMES = {"CHANGELOG.md"}
EXEMPT_FILES = {"docs/fork/PATCHSET.md", "tools/scripts/python_reference_pins_rns16.py"}

# A path component such as `rns_1_6_2_stamps.rs` or `rnsd_rpc_1_6_2.json` ties the
# generic pin names below to the 1.6 target; elsewhere the same names pin 1.5 builds.
RNS16_PATH = re.compile(r"(?:^|[_-])1_6(?:[_.-]|$)")
RNS16_PATH_SITES = {
    "PINNED_RETICULUM": re.compile(r'\bPINNED_RETICULUM:\s*&str\s*=\s*"([^"\n]*)"'),
    "PINNED": re.compile(r'\bPINNED:\s*&str\s*=\s*"([^"\n]*)"'),
    "REFERENCE": re.compile(r'^[ \t]*REFERENCE\s*=\s*"([^"\n]*)"', re.MULTILINE),
    '"reference"': re.compile(r'"reference"\s*:\s*"([^"\n]*)"'),
}
ANYWHERE_SITES = {
    "PYTHON_RETICULUM_RNS16_REF": re.compile(
        r'\bPYTHON_RETICULUM_RNS16_REF:[ \t]*(?:&str[ \t]*=[ \t]*)?"?([^\s";]+)'
    ),
}
VERSION_KEY_SITE = re.compile(r'"(1\.6\.\d+)"\s*:\s*"([^"\n]*)"')
VERSION = re.compile(r"(?<![\d.])\d+\.\d+\.\d+(?!\d|\.\d)")
COMMIT = re.compile(r"(?<![0-9A-Za-z_])[0-9a-f]{8,40}(?![0-9A-Za-z_])")


def tracked_files(root: Path) -> list[str]:
    listing = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z"],
        check=True,
        capture_output=True,
    )
    return [name for name in listing.stdout.decode("utf-8").split("\0") if name]


def fixture_files(root: Path) -> list[str]:
    return sorted(path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file())


def rns16_mirrors(
    root: Path, files: list[str], version: str, revision: str
) -> tuple[dict[str, set[str]], list[str]]:
    """Find 1.6 pin sites by shape, not by the current revision, so a file left on an old pin is reported."""
    mirrors: dict[str, set[str]] = {}
    errors: list[str] = []
    for relative in files:
        if relative in EXEMPT_FILES or Path(relative).name in EXEMPT_NAMES:
            continue
        tied_by_path = any(RNS16_PATH.search(part) for part in Path(relative).parts)
        try:
            content = (root / relative).read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError):
            continue
        if not tied_by_path and "1.6." not in content and "RNS16" not in content:
            continue
        line_starts = [0] + [match.end() for match in re.finditer("\n", content)]

        def found(kind: str, offset: int, problem: str | None) -> None:
            mirrors.setdefault(relative, set()).add(kind)
            if problem:
                errors.append(f"{relative}:{bisect.bisect_right(line_starts, offset)}: {problem}")

        named_values: set[int] = set()
        sites = dict(ANYWHERE_SITES, **(RNS16_PATH_SITES if tied_by_path else {}))
        for kind, pattern in sites.items():
            for match in pattern.finditer(content):
                named_values.add(match.start(1))
                value = match.group(1)
                found(kind, match.start(), None if value == revision else (
                    f"1.6 pin site {kind} is {value!r}, not the rns_1_6_target revision {revision}"
                ))
        for match in VERSION_KEY_SITE.finditer(content):
            named_values.add(match.start(2))
            key, value = match.groups()
            found('"1.6.x" key', match.start(), None if (key, value) == (version, revision) else (
                f"1.6 pin entry {key!r}: {value!r} is not the rns_1_6_target pin {version} {revision}"
            ))
        for offset, cited, commit in commits_beside_versions(content, line_starts):
            if offset in named_values or cited.split(".")[:2] != ["1", "6"]:
                continue
            found(PROXIMITY, offset, None if cited == version and revision.startswith(commit) else (
                f"commit `{commit}` cited beside RNS {cited} does not match the "
                f"rns_1_6_target pin {version} {revision}"
            ))
    return mirrors, errors


def commits_beside_versions(content: str, line_starts: list[int]) -> list[tuple[int, str, str]]:
    """Pair each commit-shaped hex literal with the nearest version token at most a few lines away."""
    versions = [
        (bisect.bisect_right(line_starts, match.start()), match.start(), match.end(), match.group())
        for match in VERSION.finditer(content)
    ]
    pairs: list[tuple[int, str, str]] = []
    for match in COMMIT.finditer(content):
        commit = match.group()
        if not versions or not re.search("[a-f]", commit):
            continue
        line = bisect.bisect_right(line_starts, match.start())
        nearby = [
            (start - match.end() if start >= match.end() else match.start() - end, token)
            for version_line, start, end, token in versions
            if abs(version_line - line) <= PROXIMITY_LINES
        ]
        if nearby:
            pairs.append((match.start(), min(nearby)[1], commit))
    return pairs


def check_rns16_mirrors(root: Path, files: list[str], version: str, revision: str) -> list[str]:
    mirrors, errors = rns16_mirrors(root, files, version, revision)
    for relative, kind in REQUIRED_MIRRORS.items():
        if kind not in mirrors.get(relative, set()):
            errors.append(f"{relative}: missing 1.6 client-compat mirror {kind} of {revision}")
    return errors


def write_fixture(root: Path, version: str, revision: str) -> None:
    files = {
        ".github/workflows/verify.yml": f"  PYTHON_RETICULUM_RNS16_REF: {revision}\n",
        STAMPS_FIXTURE: f'{{\n  "reference": "{revision}",\n  "reference_version": "{version}"\n}}\n',
        "crates/libs/rns-transport/tests/rns_1_6_2_stamps.rs": f'const PINNED_RETICULUM: &str = "{revision}";\n',
        "crates/libs/rns-transport/README.md": (
            f"(`RNS/Identity.py:109-124`, at RNS {version}, commit `{revision[:8]}`).\n"
        ),
        "crates/libs/rns-transport/tests/rns_1_5_4_parity.rs": f'const PINNED_RETICULUM: &str = "{"9" * 40}";\n',
        "crates/libs/rns-transport/CHANGELOG.md": "## Unreleased\n\nChecked at RNS 1.6.0, commit `c0ffee00`.\n",
    }
    for relative, content in files.items():
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8") as handle:
            handle.write(content)


def self_test(root: Path, version: str, revision: str, verify_fixture: Callable[[], list[str]]) -> None:
    stale = "0" * 40
    major, minor, patch = version.split(".")
    bumped = f"{major}.{minor}.{int(patch) + 1}"

    def assert_reported(relative: str, original: str, corrupted: str, reason: str) -> None:
        path = root / relative
        content = path.read_text(encoding="utf-8")
        assert original in content, f"{relative} fixture must carry {original!r}"
        path.write_text(content.replace(original, corrupted, 1), encoding="utf-8")
        errors = verify_fixture()
        path.write_text(content, encoding="utf-8")
        assert any(error.startswith(relative) for error in errors), reason

    assert_reported(
        "crates/libs/rns-transport/tests/rns_1_6_2_stamps.rs",
        revision,
        stale,
        "a stamps test pinning another 1.6 revision must fail verification",
    )
    assert_reported(
        "crates/libs/rns-transport/README.md",
        f"RNS {version}, commit `{revision[:8]}`",
        f"RNS {bumped}, commit `deadbeef`",
        "a README cite of another 1.6 release and commit must fail verification",
    )
    assert_reported(
        ".github/workflows/verify.yml",
        f"PYTHON_RETICULUM_RNS16_REF: {revision}",
        f"PYTHON_RETICULUM_RNS16_REF: {stale}",
        "a stale 1.6 workflow pin must fail verification",
    )
    assert_reported(
        STAMPS_FIXTURE,
        f'"reference": "{revision}"',
        '"source": "upstream"',
        "a deleted stamps fixture reference must fail verification",
    )

    discovered = root / "crates/apps/reticulumd/tests/python_rns_1_6_interop.rs"
    discovered.parent.mkdir(parents=True, exist_ok=True)
    discovered.write_text(f'const PINNED: &str = "{stale}";\n', encoding="utf-8")
    errors = verify_fixture()
    discovered.unlink()
    assert any(error.startswith(discovered.relative_to(root).as_posix()) for error in errors), (
        "a newly added 1.6 pin site carrying a stale revision must be discovered"
    )
