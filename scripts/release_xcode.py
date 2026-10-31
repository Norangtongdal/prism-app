"""Archive, export, IPA verification, and upload classification for iOS.

All external programs run through an injectable ``Runner`` so tests never
invoke ``cargo``/``xcodebuild``/``security``. Each command's combined output
is written verbatim to an owner-only, exclusively created log file in the
run directory and is *not* echoed: tool output is untrusted and may contain
account details, so the user is pointed at the log path instead.

Upload success requires the upload-only marker ``Upload succeeded`` (seen in
real xcodebuild upload output and ``IDEDistribution*.log``; see
``.agents/PROGRESS.md:555,662``). ``EXPORT SUCCEEDED`` is also printed by a
local export, so on its own it never proves an upload: it maps to uncertain.
"""

from __future__ import annotations

import os
import plistlib
import subprocess
import sys
import zipfile
from pathlib import Path
from typing import Callable, List, NamedTuple, Optional

sys.path.insert(0, str(Path(__file__).resolve().parent))

import release_fs as fs  # noqa: E402

TEAM_ID = "SVRJUE76G4"
APP_NAME = "prism.app"
SYSTEM_PATH = "/usr/bin:/bin:/usr/sbin:/sbin"
ARCHIVE_REL = Path("src-tauri/gen/apple/build/prism_iOS.xcarchive")
ARCHIVE_CMD = [
    "cargo", "tauri", "ios", "build", "--ci", "--archive-only",
    "--export-method", "app-store-connect",
]
# Commands get a generous ceiling; hitting it counts as "uncertain".
ARCHIVE_TIMEOUT = 3 * 60 * 60
EXPORT_TIMEOUT = 60 * 60
MAX_PLIST_BYTES = 1 << 20
MAX_LOG_BYTES = 64 << 20

UPLOAD_MARKER = "Upload succeeded"
EXPORT_MARKER = "EXPORT SUCCEEDED"
DUPLICATE_MARKERS = ("DUPLICATE", "-19232", "-19241", "bundle version must be higher")


class Result(NamedTuple):
    """Outcome of one external command. ``returncode`` None = timeout/signal."""

    returncode: Optional[int]
    output: str


# (argv, cwd, env or None = inherit, log file or None = capture only, timeout)
Runner = Callable[[List[str], Path, Optional[dict], Optional[Path], int], Result]


class XcodeError(Exception):
    """A build/export/verification step failed."""


def subprocess_runner(argv: List[str], cwd: Path, env: Optional[dict],
                      log: Optional[Path], timeout: int) -> Result:
    """Real runner: output to a private ``log`` (if any); timeout/signal -> None."""
    if log is None:
        try:
            proc = subprocess.run(argv, cwd=str(cwd), env=env, stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT, timeout=timeout, check=False)
        except subprocess.TimeoutExpired:
            return Result(None, "")
        code = proc.returncode if proc.returncode >= 0 else None
        return Result(code, (proc.stdout or b"").decode("utf-8", errors="replace"))
    fd = fs.open_private_log(log)
    try:
        proc = subprocess.run(argv, cwd=str(cwd), env=env, stdout=fd,
                              stderr=subprocess.STDOUT, timeout=timeout, check=False)
        code: Optional[int] = proc.returncode if proc.returncode >= 0 else None
    except subprocess.TimeoutExpired:
        code = None
    finally:
        os.close(fd)
    data = fs.read_regular(log, MAX_LOG_BYTES, tail=True)
    return Result(code, data.decode("utf-8", errors="replace"))


def system_env() -> dict:
    """Current env with system binaries first (avoids the Homebrew rsync clash)."""
    env = dict(os.environ)
    env["PATH"] = SYSTEM_PATH
    return env


def write_export_options(path: Path, destination: str) -> Path:
    if destination not in ("export", "upload"):
        raise XcodeError(f"invalid export destination {destination!r}")
    options = {
        "method": "app-store-connect",
        "teamID": TEAM_ID,
        "signingStyle": "automatic",
        "destination": destination,
        "manageAppVersionAndBuildNumber": False,
        "uploadSymbols": True,
        "testFlightInternalTestingOnly": False,
    }
    fs.write_private(path, plistlib.dumps(options))
    return path


def export_argv(archive: Path, export_dir: Path, options: Path) -> List[str]:
    return [
        "xcodebuild", "-exportArchive", "-archivePath", str(archive),
        "-exportPath", str(export_dir), "-exportOptionsPlist", str(options),
        "-allowProvisioningUpdates",
    ]


def check_info(info: object, version: str, build: str, where: str) -> None:
    """Verify the shipped Info.plist carries the exact target values."""
    if not isinstance(info, dict):
        raise XcodeError(f"{where}: Info.plist is not a dictionary")
    expected = {"CFBundleShortVersionString": version, "CFBundleVersion": build}
    for key, value in expected.items():
        actual = info.get(key)
        if actual != value:
            shown = fs.sanitize(repr(actual), 80)
            raise XcodeError(f"{where}: {key} is {shown}, expected {value!r}")
    if info.get("ITSAppUsesNonExemptEncryption") is not False:
        raise XcodeError(f"{where}: ITSAppUsesNonExemptEncryption must be false")


def _real_dir_inside(path: Path, base: Path, what: str) -> Path:
    try:
        fs.inside(path, base)
    except fs.UnsafePathError as error:
        raise XcodeError(f"{what}: {error}") from None
    if not fs.is_real_dir(path):
        raise XcodeError(f"{what} missing or not a real directory at {path}")
    return path


def build_archive(root: Path, run_dir: Path, runner: Runner) -> Path:
    """Run the Tauri archive build with the inherited PATH."""
    log = run_dir / "archive.log"
    result = runner(ARCHIVE_CMD, root, None, log, ARCHIVE_TIMEOUT)
    if result.returncode != 0:
        raise XcodeError(f"archive failed (exit {result.returncode}); see {log}")
    return _real_dir_inside(root / ARCHIVE_REL, root, "archive")


def _read_plist(path: Path, base: Path) -> object:
    try:
        fs.inside(path, base)
        return plistlib.loads(fs.read_regular(path, MAX_PLIST_BYTES))
    except (OSError, ValueError, fs.UnsafePathError, plistlib.InvalidFileException) as error:
        raise XcodeError(f"{path}: cannot read safely ({error})") from None


def verify_archive(archive: Path, version: str, build: str) -> None:
    plist = archive / "Products" / "Applications" / APP_NAME / "Info.plist"
    check_info(_read_plist(plist, archive), version, build, str(plist))


def export_ipa(archive: Path, run_dir: Path, runner: Runner) -> Path:
    """Local-only export (destination=export) with the system PATH."""
    export_dir = run_dir / "export"
    if os.path.lexists(export_dir):
        raise XcodeError(f"{export_dir}: already exists")
    options = write_export_options(run_dir / "ExportOptions.export.plist", "export")
    log = run_dir / "export.log"
    result = runner(export_argv(archive, export_dir, options), run_dir, system_env(),
                    log, EXPORT_TIMEOUT)
    if result.returncode != 0:
        raise XcodeError(f"export failed (exit {result.returncode}); see {log}")
    _real_dir_inside(export_dir, run_dir, "export directory")
    ipas = sorted(export_dir.glob("*.ipa"))
    if len(ipas) != 1:
        raise XcodeError(f"{export_dir}: expected exactly one .ipa, found {len(ipas)}")
    return ipas[0]


def verify_ipa(ipa: Path, version: str, build: str) -> None:
    """Read the IPA (regular file, no symlink) and check its Info.plist."""
    member = f"Payload/{APP_NAME}/Info.plist"
    try:
        with fs.open_regular(ipa) as stream, zipfile.ZipFile(stream) as archive:
            if archive.getinfo(member).file_size > MAX_PLIST_BYTES:
                raise XcodeError(f"{ipa}!{member}: too large")
            info = plistlib.loads(archive.read(member))
    except (OSError, KeyError, ValueError, zipfile.BadZipFile, fs.UnsafePathError,
            plistlib.InvalidFileException) as error:
        raise XcodeError(f"{ipa}: cannot read {member} ({error})") from None
    check_info(info, version, build, f"{ipa}!{member}")


def classify_upload(result: Result) -> str:
    """Map an upload result to a journal state. DUPLICATE is never success;
    ``EXPORT SUCCEEDED`` without the upload-only marker is uncertain."""
    if result.returncode is None:
        return "upload_uncertain"
    if any(marker in result.output for marker in DUPLICATE_MARKERS):
        return "upload_rejected_duplicate"
    if result.returncode != 0:
        return "upload_failed"
    if UPLOAD_MARKER in result.output and EXPORT_MARKER in result.output:
        return "upload_succeeded"
    return "upload_uncertain"


def upload(archive: Path, run_dir: Path, runner: Runner) -> str:
    """Exactly one upload attempt (destination=upload); never retried."""
    upload_dir = run_dir / "upload"
    if os.path.lexists(upload_dir):
        return "upload_failed"
    options = write_export_options(run_dir / "ExportOptions.upload.plist", "upload")
    argv = export_argv(archive, upload_dir, options)
    try:
        result = runner(argv, run_dir, system_env(), run_dir / "upload.log", EXPORT_TIMEOUT)
    except (KeyboardInterrupt, OSError):
        # The command may already have transmitted the build: never "failed".
        return "upload_uncertain"
    return classify_upload(result)
