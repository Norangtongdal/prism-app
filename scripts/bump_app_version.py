#!/usr/bin/env python3
"""Bump the app marketing version (CFBundleShortVersionString) by one step.

The version ``X.Y.Z`` lives in five files that must always agree:

- ``Cargo.toml`` and ``src-tauri/Cargo.toml`` (``[package]`` ``version`` only;
  dependency ``version`` keys are never touched),
- ``src-tauri/tauri.conf.json`` (top-level ``version``),
- ``src-tauri/gen/apple/project.yml`` (``CFBundleShortVersionString``),
- ``src-tauri/gen/apple/prism_iOS/Info.plist`` (``CFBundleShortVersionString``).

Every file is read and validated (exactly one entry each, identical values,
strict ``X.Y.Z`` without leading zeros) before anything is written. Writes
reuse ``bump_ios_build_number``'s symlink refusal, unique-temp atomic
replace, and in-process rollback. ``--dry-run`` reads only and writes nothing
(not even the lock file).
"""

from __future__ import annotations

import argparse
import fcntl
import json
import os
import re
import stat
import sys
from contextlib import contextmanager
from pathlib import Path
from typing import Callable, List, Optional, Tuple

sys.path.insert(0, str(Path(__file__).resolve().parent))

from bump_ios_build_number import (  # noqa: E402
    BumpError,
    Write,
    apply_plan,
    check_symlink_components,
)

VERSION_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$", re.ASCII)
PARTS = ("major", "minor", "patch")

CARGO_RELS = (Path("Cargo.toml"), Path("src-tauri/Cargo.toml"))
CONFIG_REL = Path("src-tauri/tauri.conf.json")
PROJECT_YML_REL = Path("src-tauri/gen/apple/project.yml")
GEN_PLIST_REL = Path("src-tauri/gen/apple/prism_iOS/Info.plist")
VERSION_RELS = CARGO_RELS + (CONFIG_REL, PROJECT_YML_REL, GEN_PLIST_REL)

YML_RE = re.compile(r"^([ \t]*CFBundleShortVersionString:[ \t]*)(\S+)()$", re.MULTILINE)
PLIST_RE = re.compile(
    r"(<key>CFBundleShortVersionString</key>\s*<string>)([^<]*)(</string>)"
)
SECTION_RE = re.compile(r"^\s*\[([^\]]*)\]\s*(#.*)?$")
TOML_VERSION_RE = re.compile(r'^(\s*version\s*=\s*")([^"]*)(".*)$')

RUN_DIR_REL = Path("target/release-ios")
LOCK_REL = RUN_DIR_REL / ".bump-app-version.lock"


def parse_version(value: object, where: object) -> Tuple[int, int, int]:
    """Return the ``(major, minor, patch)`` triple or raise ``BumpError``."""
    if not isinstance(value, str):
        raise BumpError(f"{where}: version must be a string, got {value!r}")
    match = VERSION_RE.fullmatch(value)  # `$` alone would accept a trailing newline
    if not match:
        raise BumpError(f"{where}: version {value!r} is not strict X.Y.Z")
    return int(match.group(1)), int(match.group(2)), int(match.group(3))


def next_version(old: str, part: str) -> str:
    """Advance one part and reset the lower parts to zero."""
    major, minor, patch = parse_version(old, "current")
    if part == "major":
        return f"{major + 1}.0.0"
    if part == "minor":
        return f"{major}.{minor + 1}.0"
    if part == "patch":
        return f"{major}.{minor}.{patch + 1}"
    raise BumpError(f"unknown version part {part!r}; expected one of {PARTS}")


@contextmanager
def path_lock(lock_path: Path, label: str, root: Path):
    """Advisory exclusive flock, same scheme as ``bump_ios_build_number``.

    The lock directory is created owner-only and no component from ``root``
    down to the lock file may be a symlink.
    """
    lock_path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    check_symlink_components(lock_path, root)
    fd = os.open(lock_path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise BumpError(f"another {label} run holds the lock ({lock_path})") from None
        yield
    finally:
        os.close(fd)


def _read(path: Path, root: Path) -> Tuple[str, int]:
    check_symlink_components(path, root)
    return path.read_text(encoding="utf-8"), stat.S_IMODE(path.stat().st_mode)


def _toml_entries(text: str) -> List[Tuple[int, re.Match]]:
    """Return ``version = "..."`` lines inside the ``[package]`` section."""
    section = None
    found = []
    for index, line in enumerate(text.split("\n")):
        header = SECTION_RE.match(line)
        if header:
            section = header.group(1).strip()
            continue
        match = TOML_VERSION_RE.match(line)
        if section == "package" and match:
            found.append((index, match))
    return found


def plan_toml(path: Path, root: Path) -> Tuple[str, Callable[[str], str], int, str]:
    text, mode = _read(path, root)
    entries = _toml_entries(text)
    if len(entries) != 1:
        raise BumpError(f"{path}: expected exactly one [package] version, found {len(entries)}")
    index, match = entries[0]

    def render(new: str) -> str:
        lines = text.split("\n")
        lines[index] = f"{match.group(1)}{new}{match.group(3)}"
        return "\n".join(lines)

    return match.group(2), render, mode, text


def plan_regex(path: Path, root: Path, pattern: re.Pattern):
    text, mode = _read(path, root)
    count = len(pattern.findall(text))
    if count != 1:
        raise BumpError(
            f"{path}: expected exactly one CFBundleShortVersionString entry, found {count}"
        )

    def render(new: str) -> str:
        return pattern.sub(lambda m: f"{m.group(1)}{new}{m.group(3)}", text, count=1)

    return pattern.search(text).group(2), render, mode, text


def plan_config(path: Path, root: Path):
    text, mode = _read(path, root)
    data = json.loads(text)
    if not isinstance(data, dict) or "version" not in data:
        raise BumpError(f"{path}: top-level version is missing")
    trailing = "\n" if text.endswith("\n") else ""

    def render(new: str) -> str:
        data["version"] = new
        return json.dumps(data, indent=2, ensure_ascii=False) + trailing

    return data["version"], render, mode, text


def read_versions(root: Path) -> List[Tuple[Path, object, Callable[[str], str], int, str]]:
    """Read all five version entries (value, renderer, mode, original text)."""
    entries = []
    for rel in CARGO_RELS:
        entries.append((root / rel,) + plan_toml(root / rel, root))
    entries.append((root / CONFIG_REL,) + plan_config(root / CONFIG_REL, root))
    entries.append((root / PROJECT_YML_REL,) + plan_regex(root / PROJECT_YML_REL, root, YML_RE))
    entries.append((root / GEN_PLIST_REL,) + plan_regex(root / GEN_PLIST_REL, root, PLIST_RE))
    return entries


def plan_app_version(root: Path, part: str) -> Tuple[str, str, List[Write]]:
    """Validate every target and return ``(old, new, plan)``; writes nothing."""
    if root.is_symlink():
        raise BumpError(f"{root}: refusing a symlinked root")
    entries = read_versions(root)
    for path, value, _render, _mode, _text in entries:
        parse_version(value, path)
    values = {value for _path, value, _r, _m, _t in entries}
    if len(values) != 1:
        detail = ", ".join(f"{p.relative_to(root)}={v}" for p, v, _r, _m, _t in entries)
        raise BumpError(f"app version is out of sync across files: {detail}")
    old = values.pop()
    new = next_version(old, part)
    plan = [Write(p, text, render(new), mode) for p, _v, render, mode, text in entries]
    return old, new, plan


def bump_app_version(root: Path, part: str, dry_run: bool = False) -> Tuple[str, str]:
    """Bump the app version one step and return ``(old, new)``."""
    if dry_run:
        old, new, _plan = plan_app_version(root, part)
        return old, new
    with path_lock(root / LOCK_REL, "bump_app_version", root):
        old, new, plan = plan_app_version(root, part)
        apply_plan(plan)
    return old, new


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(description="Bump the app version one step.")
    parser.add_argument("--part", choices=PARTS, required=True)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    try:
        old, new = bump_app_version(args.root, args.part, args.dry_run)
    except (BumpError, json.JSONDecodeError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(f"app version: {old} -> {new}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
