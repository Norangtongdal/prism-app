#!/usr/bin/env python3
"""Bump the iOS numeric build number (CFBundleVersion) by exactly one.

``bundle.iOS.bundleVersion`` in ``src-tauri/tauri.conf.json`` is the source of
truth for ``CFBundleVersion``. Tauri regenerates the iOS project files from
that config on every ``cargo tauri ios build`` (via xcodegen plus
``agvtool new-version -all``), so the generated copies must carry the same
value or they would silently overwrite it.

Run this script explicitly before a release build. The Tauri CLI's
``--build-number`` flag is append semantics (base + ``.<n>``), so it must not
be used to advance the base build number.

Guarantees and their honest limits:

- Every file is read and fully validated before anything is written; a
  validation failure (non-numeric, missing, duplicate, out-of-sync values)
  leaves every file untouched.
- Each file is written to a unique exclusive temp file (``tempfile.mkstemp``)
  in the target directory and ``os.replace``d, so a single file is never left
  truncated or half-written and a pre-planted temp path cannot redirect the
  write through a symlink.
- Concurrent runs of this script serialize on an advisory ``flock`` held on a
  dedicated lock file (``.bump-ios-build-number.lock``) that is created once
  and never replaced or unlinked, so its inode is stable and the exclusion
  survives the config file being replaced mid-run. This is advisory: it
  excludes other runs of this script only, not unrelated tools.
- A symlinked root, symlinked parent directories, or symlinked targets are
  refused. The symlink checks are lstat-based point-in-time checks; closing
  the check-to-write race against an active attacker would need per-component
  O_NOFOLLOW/openat semantics that Python does not portably expose, so the
  guarantee covers stale/accidental symlinks, not a racing attacker who can
  rename repo components between check and write.
- POSIX has no multi-file atomic transaction. A hard crash (SIGKILL, power
  loss) between renames can leave a mixed old/new state. This is detected on
  the next run: the out-of-sync pre-check refuses to bump and tells the
  operator to reconcile the files. In-process write errors and
  KeyboardInterrupt trigger a best-effort rollback of already-replaced files;
  if the rollback itself fails, the error says so explicitly.
- The value must be a pure ASCII decimal integer. The ceiling
  (``MAX_BUILD_NUMBER``) is a script sanity guard against typos and runaway
  automation, not a verified Apple limit: builds advance by one per release,
  so ten digits are far beyond any plausible cadence. No Apple-published
  numeric ceiling for ``CFBundleVersion`` could be verified offline.
"""

from __future__ import annotations

import argparse
import fcntl
import json
import os
import re
import stat
import sys
import tempfile
from contextlib import contextmanager
from pathlib import Path
from typing import NamedTuple

BUNDLE_VERSION_RE = re.compile(r"^\d+$", re.ASCII)
# project.yml: `CFBundleVersion: "1"` inside the prism_iOS target properties.
# Groups: 1 = prefix (indent + key + opening quote), 2 = value, 3 = quote.
PROJECT_YML_RE = re.compile(r'^([ \t]*CFBundleVersion:[ \t]*")(.*?)(")$', re.MULTILINE)
# Info.plist: the <string> value that follows the CFBundleVersion key.
PLIST_RE = re.compile(r"(<key>CFBundleVersion</key>\s*<string>)([^<]*)(</string>)")

CONFIG_REL = Path("src-tauri/tauri.conf.json")
PROJECT_YML_REL = Path("src-tauri/gen/apple/project.yml")
GEN_PLIST_REL = Path("src-tauri/gen/apple/prism_iOS/Info.plist")
# Optional merge plists Tauri also honours next to the Tauri config.
OPTIONAL_PLIST_RELS = (
    Path("src-tauri/Info.plist"),
    Path("src-tauri/Info.ios.plist"),
)

# Dedicated lock file: created on demand, never replaced or unlinked, so its
# inode is stable across config replacements (see module docstring).
LOCK_REL = Path(".bump-ios-build-number.lock")

# Sanity ceiling for the decimal build number (see module docstring).
MAX_BUILD_NUMBER = 9_999_999_999
MAX_BUILD_NUMBER_DIGITS = len(str(MAX_BUILD_NUMBER))


class Write(NamedTuple):
    """One planned file replacement with its original mode for rollback."""

    path: Path
    old_text: str
    new_text: str
    mode: int


class BumpError(Exception):
    """A precondition for bumping the build number is not met."""


def bundle_version(data: dict, config_path: Path) -> str:
    """Return the validated current build number from the parsed config."""
    try:
        value = data["bundle"]["iOS"]["bundleVersion"]
    except (KeyError, TypeError):
        raise BumpError(f"{config_path}: bundle.iOS.bundleVersion is missing") from None
    if not isinstance(value, str) or not BUNDLE_VERSION_RE.match(value):
        raise BumpError(
            f"{config_path}: bundle.iOS.bundleVersion must be a decimal integer "
            f"string, got {value!r}"
        )
    # Reject over-long digit strings before int(): the regex above happily
    # matches thousands of digits, and converting them can trip Python's
    # 4300-digit int-str limit as a raw ValueError traceback.
    if len(value) > MAX_BUILD_NUMBER_DIGITS:
        raise BumpError(
            f"{config_path}: bundle.iOS.bundleVersion has {len(value)} digits, "
            f"exceeding the {MAX_BUILD_NUMBER_DIGITS}-digit sanity limit "
            f"({MAX_BUILD_NUMBER})"
        )
    return value


@contextmanager
def exclusive_lock(root: Path):
    """Hold an advisory exclusive flock on the dedicated lock file."""
    lock_path = root / LOCK_REL
    # O_NOFOLLOW: a planted lock symlink must fail loudly, not redirect the lock.
    fd = os.open(lock_path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise BumpError(
                f"another bump_ios_build_number run holds the lock ({lock_path})"
            ) from None
        except OSError as error:
            raise BumpError(f"cannot lock {lock_path}: {error}") from None
        yield
    finally:
        os.close(fd)  # releases the flock


def check_symlink_components(path: Path, root: Path) -> None:
    """Refuse a symlinked root or any path component from root down to path."""
    if root.is_symlink():
        raise BumpError(f"{root}: refusing a symlinked root")
    current = root
    for part in path.relative_to(root).parts:
        current = current / part
        if current.is_symlink():
            raise BumpError(f"{current}: refusing to write through a symlink")


def plan_file(path: Path, pattern: re.Pattern, expected: str, new: str, root: Path) -> Write:
    """Validate one generated file and return its planned replacement."""
    check_symlink_components(path, root)
    text = path.read_text(encoding="utf-8")
    count = len(pattern.findall(text))
    if count != 1:
        raise BumpError(
            f"{path}: expected exactly one CFBundleVersion entry, found {count}"
        )
    current = pattern.search(text).group(2)
    if current != expected:
        raise BumpError(
            f"{path}: build number {current!r} is out of sync with the config "
            f"value {expected!r}; reconcile all files to one value "
            f"(e.g. after a crashed run) before bumping"
        )
    updated = pattern.sub(lambda m: f"{m.group(1)}{new}{m.group(3)}", text, count=1)
    mode = stat.S_IMODE(path.stat().st_mode)
    return Write(path, text, updated, mode)


def plan_bump(root: Path) -> tuple[str, str, list[Write]]:
    """Read and validate every target; return the full write plan."""
    config_path = root / CONFIG_REL
    check_symlink_components(config_path, root)
    config_text = config_path.read_text(encoding="utf-8")
    data = json.loads(config_text)
    old = bundle_version(data, config_path)
    new = str(int(old) + 1)
    if int(new) > MAX_BUILD_NUMBER:
        raise BumpError(
            f"{config_path}: bumped build number {new} exceeds the "
            f"{MAX_BUILD_NUMBER} sanity limit"
        )
    data["bundle"]["iOS"]["bundleVersion"] = new
    trailing = "\n" if config_text.endswith("\n") else ""
    config_mode = stat.S_IMODE(config_path.stat().st_mode)
    plan: list[Write] = [
        Write(
            config_path,
            config_text,
            json.dumps(data, indent=2, ensure_ascii=False) + trailing,
            config_mode,
        )
    ]
    plan.append(plan_file(root / PROJECT_YML_REL, PROJECT_YML_RE, old, new, root))
    plan.append(plan_file(root / GEN_PLIST_REL, PLIST_RE, old, new, root))
    for rel in OPTIONAL_PLIST_RELS:
        path = root / rel
        if path.is_file():
            plan.append(plan_file(path, PLIST_RE, old, new, root))
    return old, new, plan


def atomic_write(path: Path, text: str, mode: int) -> None:
    """Write via a unique exclusive temp file, then rename it into place."""
    fd, tmp_name = tempfile.mkstemp(
        prefix=f".{path.name}.", suffix=".bump-tmp", dir=path.parent
    )
    tmp = Path(tmp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            stream.write(text)
            stream.flush()
            os.fsync(stream.fileno())
        os.chmod(tmp, mode)
        os.replace(tmp, path)
    except BaseException:
        tmp.unlink(missing_ok=True)
        raise


def apply_plan(plan: list[Write]) -> None:
    """Replace every file atomically; roll back in-process write failures."""
    replaced: list[tuple[Path, str, int]] = []
    try:
        for write in plan:
            atomic_write(write.path, write.new_text, write.mode)
            replaced.append((write.path, write.old_text, write.mode))
    except (OSError, KeyboardInterrupt) as error:
        failures: list[str] = []
        for path, old_text, mode in reversed(replaced):
            try:
                atomic_write(path, old_text, mode)
            except (OSError, KeyboardInterrupt) as restore_error:
                failures.append(f"{path}: {restore_error}")
        detail = "; ".join(failures) or "all changes rolled back"
        if isinstance(error, KeyboardInterrupt):
            print(f"error: interrupted; {detail}", file=sys.stderr)
            raise
        raise BumpError(
            f"write failed ({error}); {detail}. If the rollback was "
            f"incomplete, reconcile the files before the next bump."
        ) from None


def bump_build_number(root: Path) -> tuple[str, str]:
    """Bump the build number and return ``(old, new)``."""
    if root.is_symlink():
        raise BumpError(f"{root}: refusing a symlinked root")
    if not (root / CONFIG_REL).is_file():
        raise BumpError(f"{root / CONFIG_REL}: not found")
    with exclusive_lock(root):
        old, new, plan = plan_bump(root)
        apply_plan(plan)
    return old, new


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Bump the iOS build number by one.")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[1],
        help="repository root (default: the directory containing scripts/)",
    )
    args = parser.parse_args(argv)
    try:
        old, new = bump_build_number(args.root)
    except (BumpError, json.JSONDecodeError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(f"iOS build number: {old} -> {new}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
