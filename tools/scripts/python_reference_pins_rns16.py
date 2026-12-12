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
EXEMPT_FILES = {
    "crates/libs/rns-transport/CHANGELOG.md",
    "docs/fork/PATCHSET.md",
    "tools/scripts/python_reference_pins_rns16.py",
}

# The generic pin names below also pin 1.5 builds, so they count as 1.6 sites only
# in a file tied to 1.6: by a path component such as `rns_1_6_2_stamps.rs` or
# `rnsd_rpc_1_6_2.json`, or by content that names a 1.6 release and no 1.5 one.
# In a file naming both, a site counts when its nearest version token is 1.6.
RNS16_PATH = re.compile(r"(?:^|[_-])1_6(?:[_.-]|$)")
NAMED_SITES = {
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

VersionToken = tuple[int, int, int, str]


def tracked_files(root: Path) -> list[str]:
    listing = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z"],
        check=True,
        capture_output=True,
    )
    return [name for name in listing.stdout.decode("utf-8").split("\0") if name]


def fixture_files(root: Path) -> list[str]:
    return sorted(path.relative_to(root).as_posix() for path in root.rglob("*") if path.is_file())


def revision_carrier(revision: str) -> str:
    """The full revision or its 8-character prefix as a whole word."""
    return rf"(?<![0-9A-Za-z_]){revision[:8]}(?:{revision[8:]})?(?![0-9A-Za-z_])"


def rns16_mirrors(
    root: Path, files: list[str], version: str, revision: str
) -> tuple[dict[str, set[str]], list[str]]:
    """Find 1.6 pin sites by shape, not by the current revision, so a file left on an old pin is reported.

    A file that carries the current revision outside every recognised site is reported too,
    since a pin move would leave it stale without any site noticing.
    """
    mirrors: dict[str, set[str]] = {}
    errors: list[str] = []
    carrier = revision_carrier(revision)
    for relative in files:
        if relative in EXEMPT_FILES:
            continue
        try:
            data = (root / relative).read_bytes()
        except OSError as error:
            errors.append(f"{relative}: cannot read tracked file: {error}")
            continue
        if b"\0" in data:
            if re.search(carrier.encode("ascii"), data):
                errors.append(f"{relative}: binary file carries the rns_1_6_target revision")
            continue
        try:
            content = data.decode("utf-8")
        except UnicodeDecodeError as error:
            errors.append(f"{relative}: tracked file is not UTF-8 text: {error}")
            continue
        kinds, problems = scan_file(relative, content, version, revision)
        errors.extend(problems)
        if kinds:
            mirrors[relative] = kinds
        elif re.search(carrier, content):
            errors.append(f"{relative}: carries the rns_1_6_target revision but no recognised 1.6 pin site")
    return mirrors, errors


def scan_file(relative: str, content: str, version: str, revision: str) -> tuple[set[str], list[str]]:
    kinds: set[str] = set()
    errors: list[str] = []
    tied_by_path = any(RNS16_PATH.search(part) for part in Path(relative).parts)
    line_starts = [0] + [match.end() for match in re.finditer("\n", content)]
    versions = [
        (bisect.bisect_right(line_starts, match.start()), match.start(), match.end(), match.group())
        for match in VERSION.finditer(content)
    ]
    names_rns16 = "RNS16" in content or any(token.startswith("1.6.") for *_, token in versions)
    names_rns15 = any(token.startswith("1.5.") for *_, token in versions)
    if not tied_by_path and not names_rns16:
        return kinds, errors

    def line_of(offset: int) -> int:
        return bisect.bisect_right(line_starts, offset)

    def found(kind: str, offset: int, problem: str | None) -> None:
        kinds.add(kind)
        if problem:
            errors.append(f"{relative}:{line_of(offset)}: {problem}")

    def named_site_applies(match: re.Match[str]) -> bool:
        if tied_by_path or not names_rns15:
            return True
        nearest = nearest_version(versions, line_of(match.start()), match.start(), match.end())
        return nearest is not None and nearest.startswith("1.6.")

    named_values: set[int] = set()
    sites = dict(ANYWHERE_SITES, **(NAMED_SITES if tied_by_path or names_rns16 else {}))
    for kind, pattern in sites.items():
        for match in pattern.finditer(content):
            if kind in NAMED_SITES and not named_site_applies(match):
                continue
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
    for offset, cited, commit in commits_beside_versions(content, line_starts, versions, revision):
        if offset in named_values or cited.split(".")[:2] != ["1", "6"]:
            continue
        found(PROXIMITY, offset, None if cited == version and revision.startswith(commit) else (
            f"commit `{commit}` cited beside RNS {cited} does not match the "
            f"rns_1_6_target pin {version} {revision}"
        ))
    return kinds, errors


def nearest_version(versions: list[VersionToken], line: int, start: int, end: int) -> str | None:
    """The version token closest to the span, looking at most a few lines away.

    A 1.6 token wins a tie, so a site midway between a 1.5 and a 1.6 cite is checked as a 1.6 pin.
    """
    nearby = [
        (version_start - end if version_start >= end else start - version_end, not token.startswith("1.6."), token)
        for version_line, version_start, version_end, token in versions
        if abs(version_line - line) <= PROXIMITY_LINES
    ]
    return min(nearby)[2] if nearby else None


def commits_beside_versions(
    content: str, line_starts: list[int], versions: list[VersionToken], revision: str
) -> list[tuple[int, str, str]]:
    """Pair each commit-shaped hex literal with the nearest version token.

    A full 40-hex literal is a commit whatever its letters. A shorter all-digit run reads
    the same as a date or an id, so it counts only as a prefix of the current revision.
    """
    pairs: list[tuple[int, str, str]] = []
    for match in COMMIT.finditer(content):
        commit = match.group()
        if len(commit) < 40 and not re.search("[a-f]", commit) and not revision.startswith(commit):
            continue
        cited = nearest_version(versions, bisect.bisect_right(line_starts, match.start()), match.start(), match.end())
        if cited:
            pairs.append((match.start(), cited, commit))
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
        "crates/libs/rns-transport/src/mixed_pins.rs": (
            "// Python 1.5.4 builds the parity fixture.\n"
            f'const PINNED_RETICULUM: &str = "{"9" * 40}";\n'
            "\n\n\n"
            f"// Python {version} signs the stamps.\n"
            f'const PINNED: &str = "{revision}";\n'
        ),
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

    def assert_added_file(relative: str, content: bytes, reported: bool, reason: str) -> None:
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
        errors = verify_fixture()
        path.unlink()
        assert any(error.startswith(relative) for error in errors) == reported, f"{reason}: {errors}"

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
        "crates/libs/rns-transport/README.md",
        f"RNS {version}, commit `{revision[:8]}`",
        f"RNS {version}, commit `{stale}`",
        "an all-digit full commit beside a 1.6 version must fail verification",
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
    assert_reported(
        "crates/libs/rns-transport/src/mixed_pins.rs",
        f'const PINNED: &str = "{revision}"',
        f'const PINNED: &str = "{stale}"',
        "a stale pin beside the 1.6 version in a file that also names 1.5 must fail verification",
    )

    assert_added_file(
        "crates/apps/reticulumd/tests/python_rns_1_6_interop.rs",
        f'const PINNED: &str = "{stale}";\n'.encode(),
        True,
        "a newly added 1.6 pin site carrying a stale revision must be discovered",
    )
    assert_added_file(
        "crates/libs/rns-transport/src/transport/tests_parts/announce_store_python.rs",
        f'// Loaded by the pinned Python {version} checkout.\n\n\n\nconst PINNED_RETICULUM: &str = "{stale}";\n'.encode(),
        True,
        "a stale pin in a file that names only 1.6, with the cue far away, must fail verification",
    )
    assert_added_file(
        "crates/libs/rns-transport/src/mixed_far_pins.rs",
        f'// Checked against Python {version} and 1.5.4.\n\n\n\nconst PINNED_RETICULUM: &str = "{stale}";\n'.encode(),
        False,
        "a pin with no nearby 1.6 version in a file that also names 1.5 must not be claimed",
    )
    assert_added_file(
        "crates/libs/rns-transport/src/tied_pins.rs",
        f'1.5.4 PINNED: &str = "unpinned" {version}\n'.encode(),
        True,
        "a wrong pin as near a 1.6 version as a 1.5 one must be claimed as a 1.6 site",
    )
    assert nearest_version([(1, 0, 5, "1.5.9"), (1, 20, 25, version)], 1, 10, 15) == version
    assert nearest_version([(1, 20, 25, version), (1, 0, 5, "1.5.9")], 1, 10, 15) == version
    assert_added_file(
        "docs/notes/pin.md",
        f"Pinned to `{revision}`.\n".encode(),
        True,
        "a file carrying the full revision in no recognised site must fail verification",
    )
    assert_added_file(
        "docs/notes/pin.md",
        f"See `{revision[:8]}` upstream.\n".encode(),
        True,
        "a file carrying the revision prefix in no recognised site must fail verification",
    )
    assert_added_file(
        "crates/libs/lxmf/CHANGELOG.md",
        b"## Unreleased\n\nChecked at RNS 1.6.0, commit `c0ffee00`.\n",
        True,
        "a CHANGELOG.md outside the exempt paths must be checked",
    )
    assert_added_file(
        "docs/notes/latin1.md",
        b"caf\xe9\n",
        True,
        "a tracked file that is not UTF-8 text must fail verification",
    )
    assert_added_file(
        "docs/notes/capture.bin",
        b"\0" + revision.encode("ascii"),
        True,
        "a binary file carrying the revision must fail verification",
    )
    assert_added_file(
        "docs/notes/capture.bin",
        b"\0\xff\xfe",
        False,
        "a binary file without the revision is skipped",
    )

    missing = "docs/notes/missing.md"
    _, errors = rns16_mirrors(root, [missing], version, revision)
    assert any(error.startswith(missing) for error in errors), "a missing tracked file must fail verification"
