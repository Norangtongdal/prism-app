#!/usr/bin/env python3
"""One-shot local iOS TestFlight release: bump, archive, export, upload once.

Usage: ``release_ios.py {major,minor,patch} [--dry-run]`` (normally through
the parent workspace's ``major.sh``/``minor.sh``/``patch.sh``).

Flow: run lock -> recover a previous interrupted run -> preflight -> plan
(``--dry-run`` stops here, writing nothing) -> snapshot -> move the old
``gen/apple/build`` aside -> bump app version and build number -> archive and
verify -> local export and IPA verify -> ``upload_started`` -> one upload
-> web and API Worker deployments.

Any failure or Ctrl-C before ``upload_started`` restores every file
byte-for-byte and puts the previous build directory back. From
``upload_started`` on nothing is rolled back; a re-run always bumps again.

Modules: ``release_journal`` (run dir, journal, snapshot), ``release_restore``
(validated restore, recovery of every unresolved earlier run),
``release_xcode`` (commands, verification, upload classification),
``release_workers`` (post-upload static/API deployment), and ``release_fs``
(symlink-safe, owner-only file primitives).

Git is only read (``rev-parse HEAD``, ``status --porcelain``); the app working
tree is released as-is, uncommitted changes included. Exit codes: 0 upload
plus Worker deployments succeeded, 1 failure, 2 upload outcome uncertain,
3 Worker deployment failed after upload succeeded (no pre-upload rollback).
"""

from __future__ import annotations

import argparse
import fcntl
import os
import shutil
import sys
from contextlib import contextmanager
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable, List, NamedTuple, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bump_app_version as app_version  # noqa: E402
import bump_ios_build_number as build_number  # noqa: E402
import release_fs as fs  # noqa: E402
import release_android as ra  # noqa: E402
import release_journal as rj  # noqa: E402
import release_restore as rr  # noqa: E402
import release_workers as rw  # noqa: E402
import release_xcode as xc  # noqa: E402

REQUIRED_TOOLS = ("cargo", "xcodebuild", "security", "trunk", "xcodegen")
SYSTEM_RSYNC = Path("/usr/bin/rsync")
RELEASE_LOCK_REL = app_version.RUN_DIR_REL / "release.lock"
TEST_TIMEOUT = 15 * 60
SHORT_TIMEOUT = 120

EXIT_OK, EXIT_FAIL, EXIT_UNCERTAIN, EXIT_WORKER_DEPLOY_FAIL = 0, 1, 2, 3
DONE_NOTE = "업로드 성공 ≠ ASC 처리 완료 ≠ TestFlight 배포 가능"
FINAL_MESSAGES = {
    "upload_succeeded": (
        EXIT_OK,
        "업로드 성공. " + DONE_NOTE + ". App Store Connect에서 처리 완료와 "
        "TestFlight 상태를 직접 확인하세요. 다시 실행하면 새 버전/빌드 번호로 +1 해서 새로 배포합니다.",
    ),
    "upload_failed": (
        EXIT_FAIL,
        "업로드 실패. 올린 버전/빌드 번호는 되돌리지 않았습니다. "
        "원인을 확인한 뒤 다시 실행하면 새로 +1 한 번호로 처음부터 다시 빌드·업로드합니다.",
    ),
    "upload_rejected_duplicate": (
        EXIT_FAIL,
        "App Store Connect가 이 버전/빌드 번호를 중복으로 거부했습니다. 성공이 아닙니다. "
        "다시 실행하면 새로 +1 한 번호로 처음부터 다시 빌드·업로드합니다.",
    ),
    "upload_uncertain": (
        EXIT_UNCERTAIN,
        "업로드 결과가 불분명합니다(시간 초과·중단·성공 표시 없음). App Store Connect에서 "
        "이 빌드가 올라갔는지 확인하세요. 다시 실행하면 불분명으로 기록하고 새로 +1 한 번호로 진행합니다.",
    ),
}

PREFLIGHT_LIMIT_NOTE = (
    "주의: 사전 점검(--dry-run 포함)은 Apple Distribution 서명 인증서와 "
    "대상 Cloudflare 계정 인증을 확인합니다. "
    "App Store Connect 로그인과 배포 프로파일 사용 가능 여부는 archive 이후 로컬 export "
    "단계에서야 확인되며, 그때 실패하면 버전·빌드 번호 파일과 build 폴더를 원래대로 "
    "되돌립니다(rollback). export가 통과한 뒤의 업로드 실패는 되돌리지 않습니다."
)

Out = Callable[[str], None]


@contextmanager
def release_lock(root: Path, dry_run: bool):
    """Whole-run flock. Dry-run never creates the lock file (writes nothing)."""
    lock_path = root / RELEASE_LOCK_REL
    fs.inside(lock_path, root)
    if not dry_run:
        with app_version.path_lock(lock_path, "release_ios", root):
            yield
        return
    if not os.path.lexists(lock_path):
        yield
        return
    fd = os.open(lock_path, os.O_RDONLY | os.O_NOFOLLOW)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise rj.ReleaseError(f"another release_ios run holds the lock ({lock_path})") from None
        yield
    finally:
        os.close(fd)


def git_state(root: Path, runner: xc.Runner) -> dict:
    """Read-only git facts for the journal; failures are recorded, not fatal."""
    head = runner(["git", "rev-parse", "HEAD"], root, None, None, SHORT_TIMEOUT)
    status = runner(["git", "status", "--porcelain"], root, None, None, SHORT_TIMEOUT)
    dirty = None
    if status.returncode == 0:
        dirty = len([line for line in status.output.splitlines() if line.strip()])
    return {
        "head": head.output.strip() if head.returncode == 0 else None,
        "dirty_count": dirty,
    }


def check_signing(root: Path, runner: xc.Runner) -> int:
    """Count matching distribution identities without printing their hashes."""
    result = runner(["security", "find-identity", "-v", "-p", "codesigning"],
                    root, None, None, SHORT_TIMEOUT)
    if result.returncode != 0:
        raise rj.ReleaseError("security find-identity 실행 실패")
    matches = [line for line in result.output.splitlines()
               if "Apple Distribution:" in line and f"({xc.TEAM_ID})" in line]
    if not matches:
        raise rj.ReleaseError(
            f"Apple Distribution ({xc.TEAM_ID}) 서명 인증서가 없습니다. 아무것도 바꾸지 않았습니다."
        )
    return len(matches)


def preflight(root: Path, part: str, runner: xc.Runner,
              which: Callable[[str], Optional[str]], dry_run: bool = False,
              env: Optional[dict] = None) -> dict:
    """Validate everything before any write; return the release plan."""
    missing = [tool for tool in REQUIRED_TOOLS if which(tool) is None]
    android_tools = ra.locate(env)
    if missing:
        raise rj.ReleaseError("필요한 도구가 PATH에 없습니다: " + ", ".join(missing))
    worker_plan = rw.preflight(root, runner, which)
    if worker_plan["api_dirty"] and not dry_run:
        raise rj.ReleaseError(
            "prism-api에 wrangler.jsonc 외의 커밋되지 않은 변경이 있어 Worker 배포를 "
            "안전하게 진행할 수 없습니다. API 변경을 정리한 뒤 다시 실행하세요: "
            + ", ".join(worker_plan["api_dirty"])
        )
    rj.check_build_dir(root)  # refuse a symlinked/non-directory build output early
    if not SYSTEM_RSYNC.is_file():
        raise rj.ReleaseError(f"{SYSTEM_RSYNC}가 없습니다 (export에 필요)")
    identities = check_signing(root, runner)
    old_version, new_version, _ = app_version.plan_app_version(root, part)
    old_build, new_build, _ = build_number.plan_bump(root)
    # tests = runner([sys.executable, "-m", "unittest", "discover", "-s", "tests"],
    #                root, None, None, TEST_TIMEOUT)
    # if tests.returncode != 0:
    #     raise rj.ReleaseError("테스트 실패 (python3 -m unittest discover -s tests):\n"
    #                           + fs.sanitize(tests.output[-4000:], 4000))
    return {
        "part": part, "identities": identities,
        "old_version": old_version, "new_version": new_version,
        "old_build": old_build, "new_build": new_build,
        "workers": worker_plan,
        "android_tools": android_tools,
    }


def print_plan(plan: dict, git: dict, out: Out) -> None:
    out(f"서명 인증서: Apple Distribution ({xc.TEAM_ID}) {plan['identities']}개 일치")
    out(f"git HEAD: {git['head']}, 커밋 안 된 변경: {git['dirty_count']}개 (그대로 빌드, git은 건드리지 않음)")
    out(f"app version: {plan['old_version']} -> {plan['new_version']}")
    out(f"iOS build number: {plan['old_build']} -> {plan['new_build']}")
    out("Android debug APK (aarch64, debug signing): build before the TestFlight upload")
    out("TestFlight 업로드 성공 후 Worker 배포 계획:")
    out("  1. trunk build --release (prism-app)")
    out("  2. wrangler deploy --config wrangler.jsonc (prism-web, wprism.bdev.io)")
    out(f"  3. prism-api LATEST_APP_VERSION={plan['new_version']} 설정 후 wrangler deploy")
    if plan["workers"]["api_dirty"]:
        out("  배포 안전장치: 현재 prism-api의 wrangler.jsonc 외 변경 때문에 "
            "실제 릴리스는 preflight에서 중단됩니다: "
            + ", ".join(plan["workers"]["api_dirty"]))
    out(PREFLIGHT_LIMIT_NOTE)


def build_and_verify(root: Path, journal: rj.Journal, plan: dict,
                     runner: xc.Runner, out: Out, android_tools: ra.Tools) -> Path:
    """Steps 5-9: everything reversible. Returns the verified archive."""
    version, build = plan["new_version"], plan["new_build"]
    rj.take_snapshot(root, journal)
    rj.move_build_dir_aside(root, journal)
    app_version.bump_app_version(root, plan["part"])
    build_number.bump_build_number(root)
    rj.record_expected(root, journal, "bumped")
    out("archive 생성 중 (cargo tauri ios build) ...")
    archive = xc.build_archive(root, journal.run_dir, runner)
    xc.verify_archive(archive, version, build)
    rj.record_expected(root, journal, "built")
    out("로컬 export 및 IPA 검증 중 ...")
    ipa = xc.export_ipa(archive, journal.run_dir, runner)
    xc.verify_ipa(ipa, version, build)
    rj.record_expected(root, journal, "exported", ipa=str(ipa))
    out("Android debug APK 빌드 중 (cargo tauri android build) ...")
    android = ra.build(root, journal.run_dir, version, build, android_tools, runner)
    out(f"Android APK: {root / android['path']}")
    rj.record_expected(root, journal, "android_built", android=android)
    return archive


def run_release(root: Path, journal: rj.Journal, plan: dict,
                runner: xc.Runner, out: Out, android_tools: ra.Tools) -> int:
    try:
        archive = build_and_verify(root, journal, plan, runner, out, android_tools)
    except BaseException as error:  # includes KeyboardInterrupt
        failed = rr.rollback(root, journal)
        reason = "중단됨 (Ctrl-C)" if isinstance(error, KeyboardInterrupt) else fs.sanitize(str(error))
        out(f"빌드/검증 실패: {reason}")
        if failed:
            out("복원 실패: " + "; ".join(failed) + f". 저장본: {journal.run_dir / 'snapshot'}")
        else:
            out("버전·빌드 번호 파일과 build 폴더를 원래대로 복원했습니다. "
                "원인을 고친 뒤 다시 실행하면 같은 번호로 다시 시도합니다.")
        return EXIT_FAIL
    journal.update("upload_started")
    out("TestFlight(App Store Connect) 업로드 1회 시도 중 ...")
    state = xc.upload(archive, journal.run_dir, runner)
    journal.update(state)
    code, message = FINAL_MESSAGES[state]
    out(f"{plan['new_version']} ({plan['new_build']}): {message}")
    if state == "upload_succeeded":
        deployment = rw.deploy(root, plan["new_version"], plan["workers"], runner,
                               journal.run_dir, out)
        journal.update(worker_deployment=deployment)
        if deployment["status"] != "succeeded":
            out("TestFlight 업로드는 성공했지만 Worker 배포에 실패했습니다. "
                "버전·빌드 번호와 업로드 결과는 되돌리지 않았습니다.")
            out(f"실패 단계: {deployment['failed_step']}: {deployment['error']}")
            if deployment.get("manual_note"):
                out(deployment["manual_note"])
            out("수동 재실행 명령:")
            for command in deployment["manual_commands"]:
                out(f"  {command}")
            out(f"실행 기록: {journal.run_dir}")
            return EXIT_WORKER_DEPLOY_FAIL
        out("웹 Worker와 prism-api 버전 공지를 모두 배포했습니다.")
    if "android" in journal.data:
        out(f"Android APK: {root / journal.data['android']['path']}")
    out(f"실행 기록: {journal.run_dir}")
    return code


class Deps(NamedTuple):
    """Injectable side effects (tests pass fakes; defaults are the real ones)."""

    runner: xc.Runner = xc.subprocess_runner
    out: Out = print
    which: Callable[[str], Optional[str]] = shutil.which
    now: Optional[datetime] = None
    env: Optional[dict] = None


def release(root: Path, part: str, dry_run: bool, deps: Optional[Deps] = None) -> int:
    deps = deps or Deps()
    runner, out = deps.runner, deps.out
    with release_lock(root, dry_run):
        rr.recover_previous(root, out, dry_run)
        plan = preflight(root, part, runner, deps.which, dry_run, deps.env)
        android_tools = plan.pop("android_tools")
        git = git_state(root, runner)
        print_plan(plan, git, out)
        if dry_run:
            out("--dry-run: 계획만 출력했고 아무것도 바꾸지 않았습니다.")
            return EXIT_OK
        run_dir = rj.create_run_dir(root, part, deps.now or datetime.now(timezone.utc))
        journal = rj.Journal(run_dir, {})
        journal.update("preflight", started=run_dir.name, git=git, plan=plan)
        return run_release(root, journal, plan, runner, out, android_tools)


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(description="Bump, build and upload the iOS app to TestFlight.")
    parser.add_argument("part", choices=app_version.PARTS)
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1],
                        help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    try:
        return release(args.root, args.part, args.dry_run)
    except (build_number.BumpError, ValueError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return EXIT_FAIL
    except KeyboardInterrupt:
        print("error: 중단됨 (Ctrl-C). 변경 전 단계였다면 바뀐 것이 없습니다.", file=sys.stderr)
        return EXIT_FAIL


if __name__ == "__main__":
    sys.exit(main())
