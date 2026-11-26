"""Post-TestFlight Cloudflare Worker build/deploy steps for an app release."""

from __future__ import annotations

import json
import os
import re
import shlex
import stat
import sys
from pathlib import Path
from typing import Callable, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bump_app_version as app_version  # noqa: E402
from bump_ios_build_number import atomic_write  # noqa: E402
import release_xcode as xc  # noqa: E402

SHORT_TIMEOUT = 120
WORKER_TIMEOUT = 60 * 60
API_CONFIG = Path("wrangler.jsonc")
APP_CONFIG = Path("wrangler.jsonc")
LATEST_VERSION_RE = re.compile(r'("LATEST_APP_VERSION"\s*:\s*")([^"]*)(")')


class WorkerDeployError(app_version.BumpError):
    """A post-upload build or Worker deployment failure."""


def api_root(app_root: Path) -> Path:
    return app_root.parent / "prism-api"


def wrangler_path(app_root: Path, which: Callable[[str], Optional[str]]) -> Optional[str]:
    local = api_root(app_root) / "node_modules/.bin/wrangler"
    if local.is_file() and os.access(local, os.X_OK):
        return str(local)
    return which("wrangler")


def api_dirty_files(app_root: Path, runner: xc.Runner) -> list[str]:
    root = api_root(app_root)
    result = runner(
        ["git", "status", "--porcelain", "--untracked-files=all"],
        root, None, None, SHORT_TIMEOUT,
    )
    if result.returncode != 0:
        raise WorkerDeployError("prism-api git 상태를 확인하지 못했습니다.")
    dirty = []
    for line in result.output.splitlines():
        path = line[3:] if len(line) > 3 else ""
        if path == str(API_CONFIG) and " -> " not in path:
            continue
        if path:
            dirty.append(path)
    return dirty


def preflight(app_root: Path, runner: xc.Runner,
              which: Callable[[str], Optional[str]]) -> dict:
    """Check Worker tools/auth and report API code dirt without writing."""
    wrangler = wrangler_path(app_root, which)
    if wrangler is None:
        raise WorkerDeployError("wrangler를 찾을 수 없습니다 (prism-api/node_modules 또는 PATH 확인).")
    api = api_root(app_root)
    if not (api / API_CONFIG).is_file():
        raise WorkerDeployError(f"prism-api 설정 파일이 없습니다: {api / API_CONFIG}")
    if not (app_root / APP_CONFIG).is_file():
        raise WorkerDeployError(f"prism-web 설정 파일이 없습니다: {app_root / APP_CONFIG}")
    try:
        api_config = json.loads((api / API_CONFIG).read_text(encoding="utf-8"))
        web_config = json.loads((app_root / APP_CONFIG).read_text(encoding="utf-8"))
        api_account = api_config["account_id"]
        web_account = web_config["account_id"]
    except (OSError, ValueError, KeyError, TypeError):
        raise WorkerDeployError("Worker 설정에서 계정 ID를 확인하지 못했습니다.") from None
    if not isinstance(api_account, str) or not api_account or web_account != api_account:
        raise WorkerDeployError("prism-api와 prism-web의 Cloudflare 계정이 일치하지 않습니다.")
    auth = runner(
        [wrangler, "whoami", "--account", api_account, "--json"],
        api, None, None, SHORT_TIMEOUT,
    )
    if auth.returncode != 0:
        raise WorkerDeployError(
            "대상 Cloudflare 계정의 wrangler 인증 확인에 실패했습니다. 로그인/권한을 확인하세요."
        )
    return {
        "wrangler": wrangler,
        "api_dirty": api_dirty_files(app_root, runner),
    }


def set_latest_app_version(config_path: Path, version: str) -> tuple[str, str]:
    """Validate and atomically replace exactly one API version variable."""
    if not app_version.VERSION_RE.fullmatch(version):
        raise WorkerDeployError(f"새 앱 버전이 SemVer X.Y.Z 형식이 아닙니다: {version!r}")
    app_version.check_symlink_components(config_path, config_path.parent)
    text = config_path.read_text(encoding="utf-8")
    matches = list(LATEST_VERSION_RE.finditer(text))
    if len(matches) != 1:
        raise WorkerDeployError(
            f"{config_path}: LATEST_APP_VERSION 항목은 정확히 하나여야 합니다 (발견: {len(matches)})"
        )
    try:
        import json
        data = json.loads(text)
    except ValueError:
        raise WorkerDeployError(f"{config_path}: 유효한 JSON 설정이 아닙니다.") from None
    try:
        current = data["vars"]["LATEST_APP_VERSION"]
    except (KeyError, TypeError):
        raise WorkerDeployError(f"{config_path}: vars.LATEST_APP_VERSION이 없습니다.") from None
    if not isinstance(current, str) or not app_version.VERSION_RE.fullmatch(current):
        raise WorkerDeployError(f"{config_path}: 현재 LATEST_APP_VERSION이 SemVer가 아닙니다.")
    if matches[0].group(2) != current:
        raise WorkerDeployError(f"{config_path}: LATEST_APP_VERSION 정규식 값과 JSON 값이 다릅니다.")
    updated = LATEST_VERSION_RE.sub(
        lambda match: match.group(1) + version + match.group(3), text, count=1,
    )
    if updated != text:
        atomic_write(config_path, updated, stat.S_IMODE(config_path.stat().st_mode))
    return current, version


def _invoke(runner: xc.Runner, argv: list[str], cwd: Path, log: Path,
            timeout: int = WORKER_TIMEOUT) -> None:
    result = runner(argv, cwd, None, log, timeout)
    if result.returncode != 0:
        raise WorkerDeployError(
            f"명령 실패 (exit {result.returncode}); 로그: {log}"
        )


def deploy(app_root: Path, version: str, plan: dict, runner: xc.Runner,
           run_dir: Path, out: Callable[[str], None]) -> dict:
    """Build/deploy web first, then update/deploy API; never rolls back app files."""
    api = api_root(app_root)
    wrangler = plan["wrangler"]
    status = {
        "status": "running",
        "web_build": "not_started",
        "web_deploy": "not_started",
        "api_version_update": "not_started",
        "api_deploy": "not_started",
        "logs": {
            "web_build": str(run_dir / "web-build.log"),
            "web_deploy": str(run_dir / "web-deploy.log"),
            "api_deploy": str(run_dir / "api-deploy.log"),
        },
    }
    qwrangler = shlex.quote(wrangler)
    web_retry = (
        f"cd {shlex.quote(str(app_root))} && trunk build --release && "
        f"{qwrangler} deploy --config wrangler.jsonc"
    )
    api_retry = f"cd {shlex.quote(str(api))} && {qwrangler} deploy"
    try:
        out("새 웹 버전 빌드 중 (trunk build --release) ...")
        _invoke(runner, ["trunk", "build", "--release"], app_root,
                run_dir / "web-build.log")
        status["web_build"] = "succeeded"

        out("prism-web (wprism.bdev.io) 배포 중 ...")
        _invoke(runner, [wrangler, "deploy", "--config", str(APP_CONFIG)], app_root,
                run_dir / "web-deploy.log")
        status["web_deploy"] = "succeeded"

        dirty = api_dirty_files(app_root, runner)
        if dirty:
            raise WorkerDeployError(
                "prism-api에 wrangler.jsonc 외 변경이 생겨 API 배포를 차단했습니다: "
                + ", ".join(dirty)
            )
        out(f"prism-api LATEST_APP_VERSION을 {version}으로 설정 중 ...")
        set_latest_app_version(api / API_CONFIG, version)
        status["api_version_update"] = "succeeded"

        dirty = api_dirty_files(app_root, runner)
        if dirty:
            raise WorkerDeployError(
                "prism-api에 wrangler.jsonc 외 변경이 생겨 API 배포 직전 차단했습니다: "
                + ", ".join(dirty)
            )
        out("prism-api 배포 중 ...")
        _invoke(runner, [wrangler, "deploy"], api, run_dir / "api-deploy.log")
        status["api_deploy"] = "succeeded"
        status["status"] = "succeeded"
        return status
    except (Exception, KeyboardInterrupt) as error:
        status["status"] = "failed"
        status["error"] = str(error)
        if status["web_build"] != "succeeded":
            status["failed_step"] = "web_build"
            status["manual_commands"] = [web_retry]
        elif status["web_deploy"] != "succeeded":
            status["failed_step"] = "web_deploy"
            status["manual_commands"] = [web_retry]
        elif status["api_version_update"] != "succeeded":
            status["failed_step"] = "api_version_update"
            status["manual_note"] = (
                "prism-api의 wrangler.jsonc 외 작업 트리를 먼저 정리하세요. "
                f"그 뒤 LATEST_APP_VERSION을 {version}으로 검증해 설정하고, "
                "미커밋 API 소스가 없는 것을 확인한 뒤 아래 API 배포 명령을 실행하세요."
            )
            status["manual_commands"] = [
                api_retry
            ]
        else:
            status["failed_step"] = "api_deploy"
            status["manual_commands"] = [api_retry]
        return status
