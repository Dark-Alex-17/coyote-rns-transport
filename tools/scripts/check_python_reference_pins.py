#!/usr/bin/env python3
"""Verify every active Python Reticulum pin matches the canonical manifest."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import python_reference_pins_rns16 as rns16


ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "tools/interop/independent-implementations.toml"


def manifest_data(manifest_path: Path = MANIFEST) -> dict[str, object]:
    with manifest_path.open("rb") as handle:
        data = tomllib.load(handle)
    if not isinstance(data, dict):
        raise ValueError("canonical manifest must be a TOML object")
    return data


def canonical_pin(manifest_path: Path = MANIFEST) -> tuple[str, str]:
    data = manifest_data(manifest_path)
    version = data["rns_reference_version"]
    revision = data["rns_reference_revision"]
    python_reference = data["python_reference"]
    if python_reference["version"] != version or python_reference["revision"] != revision:
        raise ValueError("canonical top-level and python_reference pins differ")
    return version, revision


def parity_target_pin(manifest_path: Path = MANIFEST) -> tuple[str, str]:
    target = manifest_data(manifest_path).get("parity_target")
    if not isinstance(target, dict):
        raise ValueError("canonical manifest is missing parity_target")
    version = target.get("version")
    revision = target.get("revision")
    implementation = target.get("implementation")
    repository = target.get("repository")
    if not all(isinstance(value, str) and value for value in (version, revision)):
        raise ValueError("parity_target version and revision must be non-empty strings")
    if implementation != "Reticulum-Python":
        raise ValueError("parity_target implementation must be Reticulum-Python")
    if repository != "https://github.com/markqvist/Reticulum.git":
        raise ValueError("parity_target repository is not the canonical Reticulum repository")
    if target.get("owner_issue") != 605:
        raise ValueError("parity_target owner_issue must be issue 605")
    return version, revision


def feature_update_pin(manifest_path: Path = MANIFEST) -> tuple[str, str]:
    target = manifest_data(manifest_path).get("feature_update_target")
    if not isinstance(target, dict):
        raise ValueError("canonical manifest is missing feature_update_target")
    version = target.get("version")
    revision = target.get("revision")
    if version != "1.5.5" or not isinstance(revision, str) or not revision:
        raise ValueError("feature_update_target must pin Reticulum 1.5.5")
    if target.get("implementation") != "Reticulum-Python":
        raise ValueError("feature_update_target implementation must be Reticulum-Python")
    if target.get("repository") != "https://github.com/markqvist/Reticulum.git":
        raise ValueError("feature_update_target repository is not canonical")
    return version, revision


def rns16_pin(manifest_path: Path = MANIFEST) -> tuple[str, str]:
    target = manifest_data(manifest_path).get("rns_1_6_target")
    if not isinstance(target, dict):
        raise ValueError("canonical manifest is missing rns_1_6_target")
    version = target.get("version")
    revision = target.get("revision")
    if not isinstance(version, str) or not re.fullmatch(r"1\.6\.\d+", version):
        raise ValueError("rns_1_6_target must pin a Reticulum 1.6.x release")
    if not isinstance(revision, str) or not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError("rns_1_6_target revision must be a full Git commit")
    if target.get("implementation") != "Reticulum-Python":
        raise ValueError("rns_1_6_target implementation must be Reticulum-Python")
    if target.get("repository") != "https://github.com/markqvist/Reticulum.git":
        raise ValueError("rns_1_6_target repository is not canonical")
    return version, revision


def active_mirrors() -> dict[str, tuple[str, ...]]:
    return {
        "crates/libs/lxmf-reference/src/lib.rs": (
            'PYTHON_RETICULUM_REFERENCE_VERSION: &str = "{version}"',
            'PYTHON_RETICULUM_REFERENCE_REF: &str = "{revision}"',
        ),
        ".github/workflows/verify.yml": ("PYTHON_RETICULUM_REF: {revision}",),
        ".github/workflows/performance-smoke.yml": ("checkout {revision}",),
        ".github/workflows/performance-release.yml": ("checkout {revision}",),
        ".github/workflows/hil-nightly.yml": ("ref: {revision}",),
        ".github/workflows/hil-release.yml": ("ref: {revision}",),
        "tools/benchmarks/python_impl.toml": ('reticulum = "{revision}"',),
        "xtask/src/hil/runner.rs": ('"python_rns_version".to_string(), "{version}".to_string()', '"{revision}".to_string()'),
        "crates/apps/lxmf-cli/tests/version_cli.rs": (
            'PYTHON_RETICULUM_VERSION: &str = "{version}"',
            'PYTHON_RETICULUM_REF: &str = "{revision}"',
        ),
        "README.md": (
            "release reference remains Python Reticulum {version} at",
            "`{revision}`. The separate",
        ),
        "docs/interop/README.md": ("Python Reticulum {version} at `{revision}`",),
        "docs/contracts/compatibility-contract.md": (
            "Python Reticulum compatibility is assessed against version `{version}` at commit",
            "`{revision}`. The version is diagnostic",
        ),
        "docs/runbooks/release-readiness.md": (
            "conformance `0319444b20e0815f26c6b9ceeba8fa44de037c9b`, Python Reticulum\n`{revision}`, and Python LXMF",
        ),
        "docs/fixtures/sdk-v2/rpc/sdk_negotiate_v2.response.valid.json": (
            '"python_reticulum_version": "{version}"',
            '"python_reticulum_ref": "{revision}"',
            '"version": "{version}"',
            '"revision": "{revision}"',
        ),
        "docs/fixtures/sdk-v2/rpc/sdk_snapshot_v2.response.valid.json": (
            '"python_reticulum_version": "{version}"',
            '"python_reticulum_ref": "{revision}"',
        ),
        "docs/fixtures/sdk-v2/rpc/sdk_status_v2.response.valid.json": (
            '"python_reticulum_version": "{version}"',
            '"python_reticulum_ref": "{revision}"',
        ),
        "tests/hil/lab.toml": ('"reticulum-{version}"',),
        "docs/status/current-roadmap.md": (
            "software-surface parity against Python RNS {version} at",
            "`{revision}`. The 1.5 alignment",
        ),
        "docs/status/reticulum-parity-matrix.md": (
            "The pinned Python baseline is RNS `{version}` at",
            "`{revision}`. Regenerating the strict public",
        ),
        "docs/status/rns-1.5-delta.md": (
            "The authority is tag `{version}`, peeled to",
            "`{revision}`; the previous active reference",
        ),
    }


def parity_target_mirrors() -> dict[str, tuple[str, ...]]:
    return {
        ".github/workflows/verify.yml": ("PYTHON_RETICULUM_PARITY_REF: {revision}",),
        "docs/status/current-roadmap.md": (
            "immutable RNS {version}\ndevelopment revision `{revision}`",
        ),
        "docs/status/reticulum-parity-matrix.md": (
            "`{revision}`, recorded as `{version}`",
        ),
        "docs/status/rns-1.5.4-delta.md": (
            "| Forward feature target | Reticulum-Python | `{version}` | `{revision}` |",
            "immutable development commit, not a release tag",
        ),
    }


def feature_update_mirrors() -> dict[str, tuple[str, ...]]:
    return {
        ".github/workflows/verify.yml": ("PYTHON_RETICULUM_FEATURE_REF: {revision}",),
        "docs/status/rns-1.5.5-delta.md": (
            "official Python Reticulum `{version}` tag, peeled to\n`{revision}`",
        ),
        "crates/apps/rns-tools/tests/rngit_python_interop/rns_1_5_5_markdown_download.rs": (
            'PYTHON_RETICULUM_FEATURE_REF: &str = "{revision}"',
        ),
    }


def verify(root: Path = ROOT, manifest_path: Path = MANIFEST, files: list[str] | None = None) -> list[str]:
    try:
        version, revision = canonical_pin(manifest_path)
        target_version, target_revision = parity_target_pin(manifest_path)
        feature_version, feature_revision = feature_update_pin(manifest_path)
        rns16_version, rns16_revision = rns16_pin(manifest_path)
    except (KeyError, OSError, ValueError, tomllib.TOMLDecodeError) as error:
        return [f"cannot read canonical pin: {error}"]
    if files is None:
        try:
            files = rns16.tracked_files(root)
        except (OSError, subprocess.CalledProcessError) as error:
            return [f"cannot list tracked files: {error}"]

    errors: list[str] = []
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        errors.append(f"canonical revision is not a full Git commit: {revision}")
    if not re.fullmatch(r"[0-9a-f]{40}", target_revision):
        errors.append(f"parity target revision is not a full Git commit: {target_revision}")
    if target_revision == revision:
        errors.append("parity target must remain distinct from the active release baseline")
    if not re.fullmatch(r"[0-9a-f]{40}", feature_revision):
        errors.append(f"feature update revision is not a full Git commit: {feature_revision}")

    for relative, needles in active_mirrors().items():
        path = root / relative
        try:
            content = path.read_text(encoding="utf-8")
        except OSError as error:
            errors.append(f"{relative}: cannot read mirror: {error}")
            continue
        for template in needles:
            needle = template.format(version=version, revision=revision)
            if needle not in content:
                errors.append(f"{relative}: missing canonical mirror {needle!r}")
    for relative, needles in parity_target_mirrors().items():
        path = root / relative
        try:
            content = path.read_text(encoding="utf-8")
        except OSError as error:
            errors.append(f"{relative}: cannot read parity-target mirror: {error}")
            continue
        for template in needles:
            needle = template.format(version=target_version, revision=target_revision)
            if needle not in content:
                errors.append(f"{relative}: missing parity-target mirror {needle!r}")
    for relative, needles in feature_update_mirrors().items():
        path = root / relative
        try:
            content = path.read_text(encoding="utf-8")
        except OSError as error:
            errors.append(f"{relative}: cannot read feature-update mirror: {error}")
            continue
        for template in needles:
            needle = template.format(version=feature_version, revision=feature_revision)
            if needle not in content:
                errors.append(f"{relative}: missing feature-update mirror {needle!r}")
    errors.extend(rns16.check_rns16_mirrors(root, files, rns16_version, rns16_revision))
    return errors


def self_test() -> None:
    assert "{version}" in active_mirrors()["crates/libs/lxmf-reference/src/lib.rs"][0]
    assert "{revision}" in parity_target_mirrors()[".github/workflows/verify.yml"][0]
    assert "{revision}" in feature_update_mirrors()[".github/workflows/verify.yml"][0]
    assert "{revision}" in parity_target_mirrors()["docs/status/rns-1.5.4-delta.md"][0]
    assert ROOT.name == "LXMF-rs-rns-1.5-alignment" or (ROOT / "Cargo.toml").is_file()

    version, revision = canonical_pin()
    target_version, target_revision = parity_target_pin()
    feature_version, feature_revision = feature_update_pin()
    rns16_version, rns16_revision = rns16_pin()
    active = active_mirrors()
    target = parity_target_mirrors()
    feature = feature_update_mirrors()
    interop = "crates/apps/reticulumd/tests/python_rns_1_6_interop.rs"
    kinds, problems = rns16.scan_file(
        interop, (ROOT / interop).read_text(encoding="utf-8"), rns16_version, rns16_revision
    )
    assert "PINNED" in kinds and not problems, f"{interop} PINNED must be a current 1.6 pin site: {kinds} {problems}"
    with tempfile.TemporaryDirectory(prefix="python-reference-pin-self-test-") as temp_dir:
        fixture_root = Path(temp_dir)
        fixture_manifest = fixture_root / "tools/interop/independent-implementations.toml"
        fixture_manifest.parent.mkdir(parents=True)
        fixture_manifest.write_bytes(MANIFEST.read_bytes())

        def verify_fixture() -> list[str]:
            return verify(fixture_root, fixture_manifest, rns16.fixture_files(fixture_root))

        for relative in active.keys() | target.keys() | feature.keys():
            lines = [
                template.format(version=version, revision=revision)
                for template in active.get(relative, ())
            ]
            lines.extend(
                template.format(version=target_version, revision=target_revision)
                for template in target.get(relative, ())
            )
            lines.extend(
                template.format(version=feature_version, revision=feature_revision)
                for template in feature.get(relative, ())
            )
            path = fixture_root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        rns16.write_fixture(fixture_root, rns16_version, rns16_revision)

        assert not verify_fixture(), "valid pin fixture must pass"
        rns16.self_test(fixture_root, rns16_version, rns16_revision, verify_fixture)

        unlisted = verify(fixture_root / "not-a-checkout", fixture_manifest)
        assert len(unlisted) == 1 and unlisted[0].startswith("cannot list tracked files: "), (
            f"a failing git ls-files must be reported as its own error: {unlisted}"
        )

        target_mirror = fixture_root / ".github/workflows/verify.yml"
        target_content = target_mirror.read_text(encoding="utf-8")
        target_marker = f"PYTHON_RETICULUM_PARITY_REF: {target_revision}"
        target_mirror.write_text(
            target_content.replace(
                target_marker,
                f"PYTHON_RETICULUM_PARITY_REF: {'0' * 40}",
                1,
            ),
            encoding="utf-8",
        )
        target_errors = verify_fixture()
        assert any(target_marker in error for error in target_errors), (
            "corrupt parity-target workflow pin must fail verification"
        )

        target_mirror.write_text(target_content, encoding="utf-8")
        feature_marker = f"PYTHON_RETICULUM_FEATURE_REF: {feature_revision}"
        target_mirror.write_text(
            target_content.replace(feature_marker, f"PYTHON_RETICULUM_FEATURE_REF: {'0' * 40}", 1),
            encoding="utf-8",
        )
        feature_errors = verify_fixture()
        assert any(feature_marker in error for error in feature_errors), (
            "corrupt feature-update workflow pin must fail verification"
        )

        target_mirror.write_text(target_content, encoding="utf-8")
        baseline_mirror = fixture_root / "crates/libs/lxmf-reference/src/lib.rs"
        baseline_content = baseline_mirror.read_text(encoding="utf-8")
        baseline_marker = f'PYTHON_RETICULUM_REFERENCE_REF: &str = "{revision}"'
        baseline_mirror.write_text(
            baseline_content.replace(
                baseline_marker,
                f'PYTHON_RETICULUM_REFERENCE_REF: &str = "{"0" * 40}"',
                1,
            ),
            encoding="utf-8",
        )
        baseline_errors = verify_fixture()
        assert any(baseline_marker in error for error in baseline_errors), (
            "corrupt active-reference source pin must fail verification"
        )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    errors = verify()
    if errors:
        for error in errors:
            print(f"python-reference-pins: {error}", file=sys.stderr)
        return 1
    version, revision = canonical_pin()
    target_version, target_revision = parity_target_pin()
    feature_version, feature_revision = feature_update_pin()
    rns16_version, rns16_revision = rns16_pin()
    print(
        "python-reference-pins: ok "
        f"baseline RNS {version} {revision}; "
        f"parity target RNS {target_version} {target_revision}; "
        f"feature target RNS {feature_version} {feature_revision}; "
        f"1.6 client-compat target RNS {rns16_version} {rns16_revision}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
