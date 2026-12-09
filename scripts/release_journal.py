"""Release run journal and byte-exact snapshot (record side).

Every non-dry-run release creates an owner-only run directory
``target/release-ios/<UTC-timestamp>-<part>/`` (git-ignored via ``/target/``)
holding ``journal.json``, a ``snapshot/`` copy of every file the release may
rewrite, logs, and export results.

Journal states, in order::

    preflight -> snapshotted -> bumped -> built -> exported -> android_built
      -> upload_started
      -> upload_succeeded | upload_failed | upload_uncertain
         | upload_rejected_duplicate | restored | restore_failed

States before ``upload_started`` are reversible (see ``release_restore``).
From ``upload_started`` on nothing is ever rolled back, because the build
number may already be consumed by App Store Connect.

A journal read back from disk is untrusted: ``Journal.load`` enforces the
schema, the fixed target whitelist, and symlink-free regular-file access.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import stat
import sys
from datetime import datetime
from pathlib import Path
from typing import Dict, List, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))

from bump_ios_build_number import OPTIONAL_PLIST_RELS, BumpError, atomic_write  # noqa: E402
from bump_app_version import RUN_DIR_REL, VERSION_RELS  # noqa: E402
import release_fs as fs  # noqa: E402

BUILD_RELS = (
    Path("src-tauri/tauri.conf.json"),
    Path("src-tauri/gen/apple/project.yml"),
    Path("src-tauri/gen/apple/prism_iOS/Info.plist"),
)
PBXPROJ_REL = Path("src-tauri/gen/apple/prism.xcodeproj/project.pbxproj")
BUILD_DIR_REL = Path("src-tauri/gen/apple/build")
JOURNAL_NAME = "journal.json"
RESOLVED_NAME = "journal.resolved.json"
MAX_JOURNAL_BYTES = 1 << 20
MAX_SNAPSHOT_BYTES = 16 << 20

REQUIRED_RELS = tuple(dict.fromkeys(VERSION_RELS + BUILD_RELS + (PBXPROJ_REL,)))
ALLOWED_RELS = frozenset(str(rel) for rel in REQUIRED_RELS + OPTIONAL_PLIST_RELS)
STATES = (
    "preflight", "snapshotted", "bumped", "built", "exported", "android_built", "upload_started",
    "upload_succeeded", "upload_failed", "upload_uncertain",
    "upload_rejected_duplicate", "restored", "restore_failed",
)
REVERSIBLE_STATES = ("snapshotted", "bumped", "built", "exported", "android_built")
BUILD_MOVES = (None, "none", "pending", "done")
RUN_NAME_RE = re.compile(r"^\d{8}T\d{12}Z-(major|minor|patch)(-\d{2})?$")
HEX64_RE = re.compile(r"^[0-9a-f]{64}$")


class ReleaseError(BumpError):
    """A release step failed; the message is user-facing."""


def snapshot_rels(root: Path) -> List[Path]:
    """Every file a release may rewrite (existing optional plists only)."""
    optional = [rel for rel in OPTIONAL_PLIST_RELS if os.path.lexists(root / rel)]
    return list(REQUIRED_RELS) + optional


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def file_hash(root: Path, rel: str) -> Optional[str]:
    """Hash a repo file through the symlink-safe reader; missing -> None."""
    path = root / rel
    fs.inside(path, root)
    if not os.path.lexists(path):
        return None
    return sha256_bytes(fs.read_regular(path, MAX_SNAPSHOT_BYTES))


def current_hashes(root: Path, rels: List[str]) -> Dict[str, Optional[str]]:
    return {rel: file_hash(root, rel) for rel in rels}


def run_base(root: Path) -> Path:
    return root / RUN_DIR_REL


def create_run_dir(root: Path, part: str, now: datetime) -> Path:
    """Create a fresh owner-only run directory (never reuses an existing one)."""
    base = fs.private_dir(run_base(root), root)
    # Microsecond stamp first so lexical order == chronological order.
    stamp = now.strftime("%Y%m%dT%H%M%S%fZ")
    for suffix in [""] + [f"-{n:02d}" for n in range(1, 100)]:
        run_dir = base / f"{stamp}-{part}{suffix}"
        try:
            run_dir.mkdir(mode=fs.DIR_MODE)
        except FileExistsError:
            continue
        os.chmod(run_dir, fs.DIR_MODE)
        return run_dir
    raise ReleaseError(f"{base}: cannot allocate a run directory for {stamp}")


def _check_snapshot_schema(snapshot: object) -> None:
    if not isinstance(snapshot, dict):
        raise ReleaseError("snapshot must be an object")
    unknown = sorted(set(snapshot) - ALLOWED_RELS)
    if unknown:
        raise ReleaseError(f"snapshot has non-whitelisted targets: {unknown}")
    missing = sorted(str(rel) for rel in REQUIRED_RELS if str(rel) not in snapshot)
    if missing:
        raise ReleaseError(f"snapshot is missing required targets: {missing}")
    for rel, info in snapshot.items():
        if not isinstance(info, dict) or not HEX64_RE.match(str(info.get("sha256", ""))):
            raise ReleaseError(f"snapshot[{rel}]: invalid sha256")
        mode = info.get("mode")
        if isinstance(mode, bool) or not isinstance(mode, int) or not 0 <= mode <= 0o777:
            raise ReleaseError(f"snapshot[{rel}]: invalid mode")


def _check_expected(expected: object, snapshot: dict) -> None:
    if not isinstance(expected, dict) or set(expected) != set(snapshot):
        raise ReleaseError("expected_hashes must cover exactly the snapshot targets")
    for rel, value in expected.items():
        if value is not None and not HEX64_RE.match(str(value)):
            raise ReleaseError(f"expected_hashes[{rel}]: invalid sha256")


def validate_journal(data: object) -> dict:
    """Schema check for a journal read back from disk (untrusted)."""
    if not isinstance(data, dict):
        raise ReleaseError("journal must be an object")
    if data.get("state") not in STATES:
        raise ReleaseError(f"unknown journal state {data.get('state')!r}")
    history = data.get("history", [])
    if not isinstance(history, list) or any(state not in STATES for state in history):
        raise ReleaseError("journal history has unknown states")
    if data.get("build_move") not in BUILD_MOVES:
        raise ReleaseError("journal build_move is invalid")
    if data["state"] != "preflight" or "snapshot" in data:
        _check_snapshot_schema(data.get("snapshot"))
        _check_expected(data.get("expected_hashes"), data["snapshot"])
    return data


class Journal:
    """``journal.json`` persisted atomically (owner-only) after every change."""

    def __init__(self, run_dir: Path, data: dict):
        self.run_dir = run_dir
        self.path = run_dir / JOURNAL_NAME
        self.data = data

    @classmethod
    def load(cls, run_dir: Path) -> "Journal":
        """Read and validate; raises ``ReleaseError`` on unsafe/invalid input."""
        try:
            raw = fs.read_regular(run_dir / JOURNAL_NAME, MAX_JOURNAL_BYTES)
            data = json.loads(raw.decode("utf-8"))
            return cls(run_dir, validate_journal(data))
        except (OSError, ValueError, BumpError) as error:
            raise ReleaseError(f"{run_dir / JOURNAL_NAME}: invalid journal ({error})") from None

    @property
    def state(self) -> str:
        return str(self.data.get("state"))

    def update(self, state: Optional[str] = None, **fields: object) -> None:
        if state is not None:
            if state not in STATES:
                raise ReleaseError(f"unknown journal state {state!r}")
            self.data["state"] = state
            self.data.setdefault("history", []).append(state)
        self.data.update(fields)
        text = json.dumps(self.data, indent=2, ensure_ascii=False) + "\n"
        atomic_write(self.path, text, fs.FILE_MODE)


def take_snapshot(root: Path, journal: Journal) -> None:
    """Copy original bytes and modes of every target into ``snapshot/``."""
    files = {}
    snap_root = journal.run_dir / "snapshot"
    for rel in snapshot_rels(root):
        source = root / rel
        fs.inside(source, root)
        data = fs.read_regular(source, MAX_SNAPSHOT_BYTES)
        data.decode("utf-8")  # restore goes through the UTF-8 atomic writer
        target = snap_root / rel
        fs.private_dir(target.parent, journal.run_dir)
        fs.write_private(target, data)
        mode = stat.S_IMODE(os.lstat(source).st_mode)
        files[str(rel)] = {"sha256": sha256_bytes(data), "mode": mode}
    expected = {rel: info["sha256"] for rel, info in files.items()}
    journal.update("snapshotted", snapshot=files, expected_hashes=expected)


def record_expected(root: Path, journal: Journal, state: str, **fields: object) -> None:
    """Advance the state and pin the current file hashes for crash recovery."""
    rels = list(journal.data["snapshot"].keys())
    journal.update(state, expected_hashes=current_hashes(root, rels), **fields)


def check_build_dir(root: Path) -> Path:
    """The build output dir must be absent or a real (non-symlink) directory."""
    build_dir = root / BUILD_DIR_REL
    fs.inside(build_dir, root)
    if os.path.lexists(build_dir) and not fs.is_real_dir(build_dir):
        raise fs.UnsafePathError(f"{build_dir}: not a real directory")
    return build_dir


def move_build_dir_aside(root: Path, journal: Journal) -> None:
    """Rename the existing build output into the run directory (never delete)."""
    build_dir = check_build_dir(root)
    if not os.path.lexists(build_dir):
        journal.update(build_move="none")
        return
    journal.update(build_move="pending")
    os.rename(build_dir, journal.run_dir / "previous-build")
    journal.update(build_move="done")


def run_dirs(root: Path) -> List[Path]:
    """Chronological run directories holding a ``journal.json``.

    Run-named entries that are not real directories (e.g. planted symlinks)
    are refused, not skipped.
    """
    base = run_base(root)
    fs.inside(base, root)
    if not os.path.lexists(base):
        return []
    if not fs.is_real_dir(base):
        raise fs.UnsafePathError(f"{base}: not a real directory")
    runs = []
    for entry in sorted(base.iterdir()):
        if not RUN_NAME_RE.match(entry.name):
            continue
        if not fs.is_real_dir(entry):
            raise fs.UnsafePathError(f"{entry}: run entry is not a real directory")
        if os.path.lexists(entry / JOURNAL_NAME):
            runs.append(entry)
    return runs


def latest_run(root: Path) -> Optional[Path]:
    runs = run_dirs(root)
    return runs[-1] if runs else None
