#!/usr/bin/env python3
"""Enforce AudiaCore's direct Rust dependency admission policy.

Third-party dependencies are approved once in the workspace root and member
crates inherit them with `workspace = true`. Local path dependencies must point
to declared workspace members. The check covers normal, dev, build, and
target-specific dependency tables.
"""

from __future__ import annotations

import json
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any, Iterator

ROOT = Path(__file__).resolve().parents[1]
DEPENDENCY_SECTIONS = ("dependencies", "dev-dependencies", "build-dependencies")


def fail(message: str) -> None:
    print(f"DEPENDENCY_ADMISSION_FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)


def load_manifest(path: Path) -> dict[str, Any]:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        fail(f"cannot parse {path.relative_to(ROOT)}: {error}")


def dependency_tables(manifest: dict[str, Any]) -> Iterator[tuple[str, dict[str, Any]]]:
    for section in DEPENDENCY_SECTIONS:
        table = manifest.get(section)
        if isinstance(table, dict):
            yield section, table

    targets = manifest.get("target", {})
    if not isinstance(targets, dict):
        fail("manifest [target] entry is not a table")
    for target_name, target in targets.items():
        if not isinstance(target, dict):
            fail(f"manifest target {target_name!r} is not a table")
        for section in DEPENDENCY_SECTIONS:
            table = target.get(section)
            if isinstance(table, dict):
                yield f"target.{target_name}.{section}", table


# Exact direct dependency boundaries, including test and target-specific edges.
# Cargo supplies actual package names (not manifest aliases), dependency kinds
# and target conditions. This replaces line-oriented manifest assertions.
NORMAL = {
    "audiacore-core": "",
    "audiacore-errors": "",
    "audiacore-sensitive": "",
    "audiacore-template": "audiacore-errors serde_json thiserror",
    "audiacore-error-catalog": "audiacore-errors audiacore-template serde yaml_serde",
    "audiacore-logging": "audiacore-core audiacore-errors tracing tracing-subscriber",
    "audiacore-reconcile": "",
    "audiacore-config": "audiacore-errors serde toml thiserror",
    "audiacore-host": "audiacore-errors audiacore-sensitive thiserror",
    "audiacore-host-native": "audiacore-host cap-std thiserror",
    "audiacore-events": "audiacore-core audiacore-errors thiserror",
    "audiacore-workflow": "audiacore-errors thiserror",
    "audiacore-time": "audiacore-errors",
    "audiacore-managed-content": "audiacore-errors audiacore-host audiacore-reconcile thiserror",
    "audiacore-smoke-tests": "",
}
DEV = {
    "audiacore-config": "serde",
    "audiacore-host-native": "audiacore-sensitive tempfile",
    "audiacore-logging": "audiacore-sensitive",
    "audiacore-smoke-tests": (
        "audiacore-core audiacore-errors audiacore-events audiacore-host "
        "audiacore-host-native audiacore-logging audiacore-managed-content tracing tempfile"
    ),
}


def check_layer_dependencies() -> None:
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        cwd=ROOT, text=True,
    ))
    packages = {p["name"]: p for p in metadata["packages"]}
    if packages.keys() != NORMAL.keys():
        fail(f"workspace packages differ from accepted layers: {sorted(packages.keys() ^ NORMAL.keys())}")
    for name, package in packages.items():
        expected = {(dep, "normal", None) for dep in NORMAL[name].split()}
        expected.update((dep, "dev", None) for dep in DEV.get(name, "").split())
        if name == "audiacore-host-native":
            expected.add(("cap-fs-ext", "normal", "cfg(unix)"))
        actual = {(d["name"], d["kind"] or "normal", d["target"]) for d in package["dependencies"]}
        if actual != expected:
            fail(f"{name}: dependency edges differ; missing {expected - actual}; extra {actual - expected}")
        for dependency in package["dependencies"]:
            target = packages.get(dependency["name"])
            if target:
                if dependency["source"] is not None or Path(dependency.get("path", "")).resolve() != Path(target["manifest_path"]).parent.resolve():
                    fail(f"{name}: {dependency['name']} must resolve to its workspace package")
    print("LAYER_DEPENDENCIES_OK")


def main() -> None:
    root_manifest = load_manifest(ROOT / "Cargo.toml")
    workspace = root_manifest.get("workspace")
    if not isinstance(workspace, dict):
        fail("root Cargo.toml has no [workspace] table")

    members = workspace.get("members")
    if not isinstance(members, list) or not all(isinstance(member, str) for member in members):
        fail("workspace.members must be an explicit string list")

    approved = workspace.get("dependencies")
    if not isinstance(approved, dict):
        fail("root Cargo.toml has no [workspace.dependencies] approval table")

    member_dirs = {(ROOT / member).resolve() for member in members}
    problems: list[str] = []

    for member in members:
        manifest_path = ROOT / member / "Cargo.toml"
        if not manifest_path.is_file():
            problems.append(f"{member}: missing Cargo.toml")
            continue

        manifest = load_manifest(manifest_path)
        for section, dependencies in dependency_tables(manifest):
            for name, specification in dependencies.items():
                location = f"{manifest_path.relative_to(ROOT)} [{section}] {name}"

                if isinstance(specification, str):
                    problems.append(
                        f"{location}: direct third-party version must inherit an approved workspace dependency"
                    )
                    continue

                if not isinstance(specification, dict):
                    problems.append(f"{location}: unsupported dependency declaration")
                    continue

                if specification.get("workspace") is True:
                    if name not in approved:
                        problems.append(
                            f"{location}: workspace dependency is not approved in [workspace.dependencies]"
                        )
                    forbidden = {"path", "git", "registry", "version"}.intersection(specification)
                    if forbidden:
                        problems.append(
                            f"{location}: inherited dependency also declares {', '.join(sorted(forbidden))}"
                        )
                    continue

                path = specification.get("path")
                if isinstance(path, str):
                    resolved = (manifest_path.parent / path).resolve()
                    if resolved not in member_dirs:
                        problems.append(
                            f"{location}: path dependency resolves outside declared workspace members: {path}"
                        )
                    continue

                problems.append(
                    f"{location}: registry/git dependency must be approved at workspace root and use workspace = true"
                )

    if problems:
        print("DEPENDENCY_ADMISSION_FAIL: direct dependency policy violations", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        raise SystemExit(1)

    print("DIRECT_DEPENDENCY_ADMISSION_OK")
    check_layer_dependencies()


if __name__ == "__main__":
    main()
