#!/usr/bin/env python3
"""Check AudiaCore's file naming and physical test separation."""

from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
SNAKE = re.compile(r"[a-z][a-z0-9]*(?:_[a-z0-9]+)*")
KEBAB = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
TEST_DECL = re.compile(
    r'^\s*#\[cfg\(test\)\]\s*\n\s*#\[path = "([^"]+)"\]\s*\n\s*mod tests;\s*$',
    re.MULTILINE,
)


def main() -> None:
    problems = []
    for package in [*sorted((ROOT / "crates").iterdir()), ROOT / "tests/smoke"]:
        if not (package / "Cargo.toml").is_file():
            continue
        unit = package / "tests/unit"
        referenced = set()
        for path in (package / "src").rglob("*.rs"):
            relative = path.relative_to(package / "src")
            if not all(SNAKE.fullmatch(part) for part in (*relative.parts[:-1], path.stem)):
                problems.append(f"{path}: source module names must be snake_case")
            source = path.read_text(encoding="utf-8")
            if re.search(r"^\s*#\[test\]", source, re.MULTILINE):
                problems.append(f"{path}: test implementation belongs in tests/")
            for match in TEST_DECL.finditer(source):
                target = (path.parent / match.group(1)).resolve()
                if not target.is_relative_to(unit.resolve()) or not target.is_file():
                    problems.append(f"{path}: unit-test module must reference an existing tests/unit/ file")
                referenced.add(target)
            if re.search(r"^\s*#\[cfg\(test\)\]", TEST_DECL.sub("", source), re.MULTILINE):
                problems.append(f"{path}: use a conditional external unit-test module")
        for path in (package / "tests").rglob("*.rs"):
            relative = path.relative_to(package / "tests")
            if len(relative.parts) == 1:
                valid = KEBAB.fullmatch(path.stem)
            else:
                valid = all(SNAKE.fullmatch(part) for part in (*relative.parts[:-1], path.stem))
            if not valid:
                problems.append(f"{path}: test target/module naming mismatch")
        for path in unit.rglob("*.rs"):
            if path.resolve() not in referenced:
                problems.append(f"{path}: unit-test file has no owning conditional module")
    if problems:
        raise SystemExit("RUST_LAYOUT_FAIL:\n" + "\n".join(problems))
    print("RUST_LAYOUT_OK")


if __name__ == "__main__":
    main()
