"""Debug-signed Android APK phase for the local release flow.

The APK is built *before* the TestFlight upload so a failed Android build
rolls the release back with the existing snapshot/restore path. This phase
only produces a debug-signed APK; release signing and Play upload are out of
scope. The Android versionCode is the one Tauri derives from the SemVer
``version`` (0.6.6 -> 6006), so it increases with every release.
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path
from typing import NamedTuple, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))

import release_fs as fs  # noqa: E402
from release_xcode import Result, Runner  # noqa: E402

BUILD_CMD = ["cargo", "tauri", "android", "build", "--debug", "--apk",
             "--target", "aarch64", "--ci"]
BUILD_TIMEOUT = 60 * 60
APK_REL = Path("src-tauri/gen/android/app/build/outputs/apk")
OUTPUT_REL = Path("target/release-android")
MAX_APK_BYTES = 512 << 20
PACKAGE_RE = re.compile(r"package: name='([^']+)' versionCode='(\d+)' versionName='([^']+)'")
CERT_MARKER = "CN=Android Debug"


class AndroidError(Exception):
    """The Android toolchain or build failed; the message is user-facing."""


class Tools(NamedTuple):
    java_home: Path
    android_home: Path
    ndk_home: Path
    aapt2: Path
    apksigner: Path


def _first_dir(*candidates: Optional[Path]) -> Optional[Path]:
    for candidate in candidates:
        if candidate and candidate.is_dir():
            return candidate
    return None


def _latest_child(parent: Path) -> Optional[Path]:
    if not parent.is_dir():
        return None
    dirs = [entry for entry in parent.iterdir() if entry.is_dir()]
    return sorted(dirs, key=lambda entry: entry.name, reverse=True)[0] if dirs else None


def locate(env: Optional[dict] = None) -> Tools:
    """Resolve Android/Java tools from the env or the Homebrew defaults."""
    env = env if env is not None else os.environ
    java_home = _first_dir(Path(env["JAVA_HOME"]) if env.get("JAVA_HOME") else None,
                           Path("/opt/homebrew/opt/openjdk@17"))
    android_home = _first_dir(Path(env["ANDROID_HOME"]) if env.get("ANDROID_HOME") else None,
                              Path("/opt/homebrew/share/android-commandlinetools"),
                              Path.home() / "Library/Android/sdk")
    if not java_home or not android_home:
        raise AndroidError(
            "Android 도구를 찾지 못했습니다. JAVA_HOME과 ANDROID_HOME(또는 Homebrew "
            "android-commandlinetools)을 준비하세요.")
    build_tools = _latest_child(android_home / "build-tools")
    ndk_home = _first_dir(Path(env["NDK_HOME"]) if env.get("NDK_HOME") else None,
                          _latest_child(android_home / "ndk"))
    aapt2 = build_tools / "aapt2" if build_tools else None
    apksigner = build_tools / "apksigner" if build_tools else None
    if not build_tools or not aapt2.is_file() or not apksigner.is_file():
        raise AndroidError(
            f"{android_home}: build-tools(aapt2/apksigner)를 찾지 못했습니다. "
            "sdkmanager로 build-tools를 설치하세요.")
    if not ndk_home:
        raise AndroidError(f"{android_home}: NDK를 찾지 못했습니다. sdkmanager로 NDK를 설치하세요.")
    return Tools(java_home, android_home, ndk_home, aapt2, apksigner)


def build_env(tools: Tools) -> dict:
    env = dict(os.environ)
    env["JAVA_HOME"] = str(tools.java_home)
    env["ANDROID_HOME"] = str(tools.android_home)
    env["NDK_HOME"] = str(tools.ndk_home)
    env["PATH"] = ":".join([
        str(tools.java_home / "bin"), str(tools.android_home / "platform-tools"),
        str(tools.aapt2.parent), env.get("PATH", ""),
    ])
    return env


def _apk_in(root: Path) -> Path:
    base = root / APK_REL
    apks = sorted(base.rglob("*.apk")) if base.is_dir() else []
    apks = [apk for apk in apks if apk.is_file() and "debug" in apk.name]
    if len(apks) != 1:
        raise AndroidError(f"{base}: expected exactly one debug APK, found {len(apks)}")
    fs.inside(apks[0], root)
    return apks[0]


def verify_apk(root: Path, apk: Path, version: str, tools: Tools,
               runner: Runner, run_dir: Path) -> str:
    """Check package, debug certificate and versionName; return versionCode."""
    badging = runner([str(tools.aapt2), "dump", "badging", str(apk)], root, None,
                     run_dir / "android-badging.log", 120)
    if badging.returncode != 0:
        raise AndroidError(f"aapt2 badging failed; see {run_dir / 'android-badging.log'}")
    match = PACKAGE_RE.search(badging.output)
    if not match:
        raise AndroidError("aapt2 badging output has no package line")
    package, version_code, version_name = match.groups()
    if package != "com.norangtongdal.prism" or version_name != version:
        raise AndroidError(
            f"APK is {package} {version_name}, expected com.norangtongdal.prism {version}")
    certs = runner([str(tools.apksigner), "verify", "--print-certs", str(apk)], root, None,
                   run_dir / "android-certs.log", 120)
    if certs.returncode != 0 or CERT_MARKER not in certs.output:
        raise AndroidError(f"APK is not debug-signed; see {run_dir / 'android-certs.log'}")
    return version_code


def build(root: Path, run_dir: Path, version: str, build: str, tools: Tools,
          runner: Runner) -> dict:
    """Build the debug APK, verify it, and copy it to a stable output path."""
    log = run_dir / "android-build.log"
    result = runner(BUILD_CMD, root, build_env(tools), log, BUILD_TIMEOUT)
    if result.returncode != 0:
        raise AndroidError(f"Android build failed (exit {result.returncode}); see {log}")
    apk = _apk_in(root)
    version_code = verify_apk(root, apk, version, tools, runner, run_dir)
    out_dir = root / OUTPUT_REL / f"{version}-{build}"
    fs.private_dir(out_dir, root)
    target = out_dir / f"prism-{version}.apk"
    fs.inside(target, root)
    if os.path.lexists(target):
        if not target.is_file() or target.is_symlink():
            raise AndroidError(f"{target}: refusing to replace a non-regular path")
        target.unlink()
    source = fs.read_regular(apk, MAX_APK_BYTES)
    fs.write_private(target, source)
    import hashlib
    return {"path": str(target.relative_to(root)), "version_code": version_code,
            "version_name": version, "apk_sha256": hashlib.sha256(source).hexdigest()}


def output_path(root: Path, version: str, build: str) -> Path:
    return root / OUTPUT_REL / f"{version}-{build}" / f"prism-{version}.apk"
