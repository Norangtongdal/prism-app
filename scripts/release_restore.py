"""Snapshot restore and recovery of interrupted previous runs.

Restore is validate-then-write: every snapshot entry must be whitelisted
(checked by ``Journal.load``/``validate_journal``), its snapshot copy must be
a symlink-free regular file under the run directory whose SHA-256 matches the
journal, and its repo target must be a symlink-free regular file (or absent)
under the root. Only when *all* entries pass is anything written; otherwise
nothing is touched and the failures are returned.

Recovery inspects *every* run journal, not just the newest, so an older
``upload_started`` or ``restore_failed`` run can never be lost behind a newer
one.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import Callable, List, Tuple

sys.path.insert(0, str(Path(__file__).resolve().parent))

from bump_ios_build_number import BumpError, atomic_write  # noqa: E402
import release_fs as fs  # noqa: E402
import release_journal as rj  # noqa: E402

Out = Callable[[str], None]
UNRESOLVED_HINT = (
    "수동으로 정리한 뒤 '{journal}' 파일 이름을 '" + rj.RESOLVED_NAME + "'로 바꾸면 "
    "다음 실행이 이 기록을 건너뜁니다."
)


def _validated_entries(root: Path, run_dir: Path, snapshot: dict) -> Tuple[list, List[str]]:
    """Check every entry; return ``(writes, failures)`` without writing."""
    rj.validate_journal({"state": "snapshotted", "snapshot": snapshot,
                         "expected_hashes": {k: None for k in snapshot}})
    writes, failed = [], []
    for rel, info in sorted(snapshot.items()):
        target, copy = root / rel, run_dir / "snapshot" / rel
        try:
            fs.inside(target, root)
            fs.inside(copy, run_dir)
            if os.path.lexists(target):
                fs.read_regular(target, rj.MAX_SNAPSHOT_BYTES)  # type/symlink check
            data = fs.read_regular(copy, rj.MAX_SNAPSHOT_BYTES)
            if rj.sha256_bytes(data) != info["sha256"]:
                raise rj.ReleaseError("snapshot copy digest mismatch")
            writes.append((target, data.decode("utf-8"), int(info["mode"])))
        except (OSError, BumpError, ValueError) as error:
            failed.append(f"{rel}: {error}")
    return writes, failed


def restore_snapshot(root: Path, run_dir: Path, snapshot: dict) -> List[str]:
    """Restore every snapshotted file byte-for-byte; return failed paths.

    Any validation failure means *no* file is written.
    """
    try:
        writes, failed = _validated_entries(root, run_dir, snapshot)
    except BumpError as error:
        return [f"snapshot: {error}"]
    if failed:
        return failed
    for target, text, mode in writes:
        try:
            atomic_write(target, text, mode)
        except OSError as error:
            failed.append(f"{target.relative_to(root)}: {error}")
    return failed


def plan_build_restore(root: Path, journal: rj.Journal) -> List[Tuple[Path, Path]]:
    """Validate the build-dir moves this run needs to undo; rename nothing."""
    move = journal.data.get("build_move")
    if move is None:
        return []  # the build dir was never touched by this run
    build_dir = rj.check_build_dir(root)
    previous = journal.run_dir / "previous-build"
    parked = journal.run_dir / "failed-build"
    fs.inside(previous, journal.run_dir)
    has_previous = fs.is_real_dir(previous)
    if os.path.lexists(previous) and not has_previous:
        raise fs.UnsafePathError(f"{previous}: not a real directory")
    renames = []
    if os.path.lexists(build_dir) and (move == "none" or has_previous):
        if os.path.lexists(parked):
            raise fs.UnsafePathError(f"{parked}: already exists")
        renames.append((build_dir, parked))
    if has_previous:
        renames.append((previous, build_dir))
    return renames


def rollback(root: Path, journal: rj.Journal) -> List[str]:
    """Restore files and build dir; record ``restored`` or ``restore_failed``.

    Both the file snapshot and the build-dir moves are validated before the
    first write; any validation failure leaves everything untouched.
    """
    if "snapshot" not in journal.data:
        # Failed before the snapshot was recorded: no repo file was changed.
        journal.update("restored", restore_failures=[])
        return []
    try:
        renames = plan_build_restore(root, journal)
        failed = restore_snapshot(root, journal.run_dir, journal.data["snapshot"])
    except (OSError, BumpError) as error:
        renames, failed = [], [f"{rj.BUILD_DIR_REL}: {error}"]
    for source, target in renames if not failed else []:
        try:
            os.rename(source, target)
        except OSError as error:
            failed.append(f"{rj.BUILD_DIR_REL}: {error}")
            break
    journal.update("restore_failed" if failed else "restored", restore_failures=failed)
    return failed


def _hint(journal: rj.Journal) -> str:
    return UNRESOLVED_HINT.format(journal=journal.path)


def _blocking(journals: List[rj.Journal]) -> None:
    """Raise for any state that needs a human before a new run may start."""
    for journal in journals:
        if journal.state == "restore_failed":
            raise rj.ReleaseError(
                f"이전 실행({journal.run_dir.name})의 복원이 실패한 상태입니다. "
                f"저장본: {journal.run_dir / 'snapshot'}. {_hint(journal)}"
            )
    reversible = [j for j in journals if j.state in rj.REVERSIBLE_STATES]
    if len(reversible) > 1 or (reversible and reversible[0] is not journals[-1]):
        names = ", ".join(j.run_dir.name for j in reversible)
        raise rj.ReleaseError(
            f"중단된 실행이 여러 개이거나 최신이 아닙니다({names}). 자동 복원하지 않았습니다"
            f"(쓰기 없음). {_hint(reversible[0])}"
        )


def recover_previous(root: Path, out: Out, dry_run: bool = False) -> None:
    """Handle every unresolved previous run before a new run starts.

    Raises ``ReleaseError`` (exit 1) when the operator must re-run or resolve
    manually; returns normally when the new run may proceed. All journals are
    loaded, validated, and the interrupted run's file hashes checked before
    any write.
    """
    journals = [rj.Journal.load(run_dir) for run_dir in rj.run_dirs(root)]
    if not journals:
        return
    _blocking(journals)
    interrupted = journals[-1] if journals[-1].state in rj.REVERSIBLE_STATES else None
    if interrupted is not None:
        _check_recoverable(root, interrupted, dry_run)
    for journal in journals:
        if journal.state == "upload_started":
            out(f"이전 실행({journal.run_dir.name})의 업로드 결과가 불분명합니다. "
                "불분명으로 기록하고 새 번호로 진행합니다.")
            if not dry_run:
                journal.update("upload_uncertain", recovered_from="upload_started")
        elif journal.state == "preflight" and not dry_run:
            # Killed before the snapshot was recorded: no repo file was changed.
            journal.update("restored", recovered_from="preflight")
    if interrupted is not None:
        _restore_interrupted(root, interrupted)


def _check_recoverable(root: Path, journal: rj.Journal, dry_run: bool) -> None:
    snapshot = journal.data["snapshot"]
    now = rj.current_hashes(root, list(snapshot.keys()))
    original = {rel: info["sha256"] for rel, info in snapshot.items()}
    if now not in (journal.data["expected_hashes"], original):
        raise rj.ReleaseError(
            f"이전 실행({journal.run_dir.name})이 '{journal.state}' 단계에서 중단됐고 "
            f"파일이 기록과 달라 자동 복원하지 않았습니다(쓰기 없음). "
            f"저장본: {journal.run_dir / 'snapshot'}. {_hint(journal)}"
        )
    if dry_run:
        raise rj.ReleaseError(
            f"이전 중단 실행({journal.run_dir.name})이 있습니다. --dry-run 없이 실행하면 복원합니다."
        )


def _restore_interrupted(root: Path, journal: rj.Journal) -> None:
    failed = rollback(root, journal)
    if failed:
        raise rj.ReleaseError(
            "이전 중단 실행의 복원에 실패했습니다: " + "; ".join(failed)
            + f". 저장본: {journal.run_dir / 'snapshot'}. {_hint(journal)}"
        )
    raise rj.ReleaseError("이전 중단 실행을 복원했습니다. 다시 실행하세요")
