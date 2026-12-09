"""Tests for scripts/release_ios.py with a fake Runner (no cargo/xcodebuild)."""

import hashlib
import io
import json
import plistlib
import shutil
import sys
import tempfile
import unittest
import zipfile
from contextlib import redirect_stderr
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import release_android as ra  # noqa: E402
import release_ios  # noqa: E402
import release_journal as rj  # noqa: E402
import release_workers as rw  # noqa: E402
import release_xcode as xc  # noqa: E402

CONFIG_REL = "src-tauri/tauri.conf.json"
PLIST_REL = "src-tauri/gen/apple/prism_iOS/Info.plist"
FIXTURE_RELS = (
    "Cargo.toml", "src-tauri/Cargo.toml", CONFIG_REL, "src-tauri/gen/apple/project.yml",
    PLIST_REL, "src-tauri/gen/apple/prism.xcodeproj/project.pbxproj",
)
IDENTITY = '  1) 0000 "Apple Distribution: Example (SVRJUE76G4)"\n     1 valid identities found\n'
UPLOAD_OK = xc.Result(0, "Upload succeeded\n** EXPORT SUCCEEDED **\n")


def make_repo(base: Path) -> Path:
    """Disposable app root: real version files plus a dirty marker and old build."""
    root = base / "repo"
    for rel in FIXTURE_RELS:
        dst = root / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / rel, dst)
    yml = root / "src-tauri/gen/apple/project.yml"
    yml.write_text(yml.read_text(encoding="utf-8") + "\n# uncommitted-marker\n", encoding="utf-8")
    old_build = root / rj.BUILD_DIR_REL
    old_build.mkdir(parents=True)
    (old_build / "old-marker.txt").write_text("previous build\n", encoding="utf-8")
    shutil.copy(ROOT / "wrangler.jsonc", root / "wrangler.jsonc")
    # Fake Android/Java toolchain for preflight (the runner fakes every call).
    sdk = base / "sdk"
    for rel in ("build-tools/37.0.0/aapt2", "build-tools/37.0.0/apksigner", "ndk/27.2.12479018/ndk-build"):
        path = sdk / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("", encoding="utf-8")
    java = base / "java"
    (java / "bin").mkdir(parents=True)
    api = root.parent / "prism-api"
    api.mkdir()
    (api / "wrangler.jsonc").write_text(
        '{"account_id":"dc198a113e8dcc39c2258f8fbddecb99",'
        '"vars":{"LATEST_APP_VERSION":"0.3.3"}}\n', encoding="utf-8",
    )
    return root


def tree_digest(root: Path) -> dict:
    """Hash every tracked-like file; run outputs (target/, the existing
    build-number bump's own git-ignored lock file) are excluded."""
    return {
        str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(root.rglob("*"))
        if p.is_file() and "target" not in p.parts and p.name != ".bump-ios-build-number.lock"
    }


def config(root: Path) -> dict:
    return json.loads((root / CONFIG_REL).read_text(encoding="utf-8"))


def info_for(root: Path, **override) -> bytes:
    data = config(root)
    info = {
        "CFBundleShortVersionString": data["version"],
        "CFBundleVersion": data["bundle"]["iOS"]["bundleVersion"],
        "ITSAppUsesNonExemptEncryption": False,
    }
    info.update(override)
    return plistlib.dumps(info)


class FakeRunner:
    """Scripted stand-in for every external command; unknown argv is an error."""

    def __init__(self, root: Path):
        self.root = root
        self.calls = []
        self.unknown = []
        self.identity = IDENTITY
        self.upload_result = UPLOAD_OK
        self.archive_info = {}
        self.ipa_info = {}
        self.archive_raises = None
        self.export_code = 0
        self.api_dirty = ""
        self.auth_code = 0
        self.worker_failure = None
        self.worker_calls = []
        self.android_code = 0
        self.android_badging = None

    def __call__(self, argv, cwd, env, log, timeout):
        self.calls.append((list(argv), env))
        if argv[0] == "trunk" or Path(argv[0]).name == "wrangler":
            self.worker_calls.append((list(argv), cwd))
        if log is not None:
            log.write_text("fake log\n", encoding="utf-8")
        head = argv[:2]
        if head == ["git", "rev-parse"]:
            return xc.Result(0, "abc123\n")
        if head == ["git", "status"]:
            if argv[-1:] == ["--untracked-files=all"]:
                return xc.Result(0, self.api_dirty)
            return xc.Result(0, " M a\n?? b\n")
        if Path(argv[0]).name == "wrangler" and argv[1] == "whoami":
            return xc.Result(self.auth_code, "authenticated\n")
        if argv[:4] == ["cargo", "tauri", "android", "build"]:
            if self.android_code:
                return xc.Result(self.android_code, "android failed\n")
            apk = self.root / ra.APK_REL / "universal/debug/app-universal-debug.apk"
            apk.parent.mkdir(parents=True, exist_ok=True)
            apk.write_bytes(b"fake-apk")
            return xc.Result(0, "android built\n")
        if Path(argv[0]).name == "aapt2":
            if self.android_badging is not None:
                return xc.Result(0, self.android_badging)
            version = config(self.root)["version"]
            return xc.Result(0, f"package: name='com.norangtongdal.prism' versionCode='6006' versionName='{version}'\n")
        if Path(argv[0]).name == "apksigner":
            return xc.Result(0, "V2 Signer: certificate DN: C=US, O=Android, CN=Android Debug\n")
        if argv[0] == "trunk":
            return xc.Result(1 if self.worker_failure == "web_build" else 0, "fake build\n")
        if Path(argv[0]).name == "wrangler" and argv[1] == "deploy":
            stage = "web_deploy" if "--config" in argv else "api_deploy"
            return xc.Result(1 if self.worker_failure == stage else 0, "fake deploy\n")
        if argv[0] == "security":
            return xc.Result(0, self.identity)
        if argv[1:4] == ["-m", "unittest", "discover"]:
            return xc.Result(0, "OK\n")
        if argv == xc.ARCHIVE_CMD:
            return self.archive()
        if argv[:2] == ["xcodebuild", "-exportArchive"]:
            return self.export(argv)
        self.unknown.append(argv)
        raise AssertionError(f"unexpected command {argv}")

    def archive(self):
        if self.archive_raises is not None:
            raise self.archive_raises
        app = self.root / xc.ARCHIVE_REL / "Products/Applications/prism.app"
        app.mkdir(parents=True)
        (app / "Info.plist").write_bytes(info_for(self.root, **self.archive_info))
        return xc.Result(0, "archived\n")

    def export(self, argv):
        options = plistlib.loads(Path(argv[argv.index("-exportOptionsPlist") + 1]).read_bytes())
        if options["destination"] == "upload":
            return self.upload_result
        if self.export_code:
            return xc.Result(self.export_code, "Copy failed\n")
        export_dir = Path(argv[argv.index("-exportPath") + 1])
        export_dir.mkdir(parents=True)
        with zipfile.ZipFile(export_dir / "prism.ipa", "w") as archive:
            archive.writestr("Payload/prism.app/Info.plist", info_for(self.root, **self.ipa_info))
        return xc.Result(0, "** EXPORT SUCCEEDED **\n")

    def commands(self, name):
        return [(argv, env) for argv, env in self.calls if argv[0] == name]


class ReleaseTestCase(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = make_repo(Path(tmp.name))
        self.runner = FakeRunner(self.root)
        self.clock = datetime(2026, 10, 30, tzinfo=timezone.utc)
        self.lines = []

    def tearDown(self):
        self.assertEqual(self.runner.unknown, [])

    def release(self, part="patch", dry_run=False):
        self.clock += timedelta(seconds=1)
        env = {
            "JAVA_HOME": str(self.root.parent / "java"),
            "ANDROID_HOME": str(self.root.parent / "sdk"),
            "NDK_HOME": str(self.root.parent / "sdk/ndk/27.2.12479018"),
        }
        deps = release_ios.Deps(self.runner, self.lines.append, lambda tool: f"/fake/{tool}", self.clock, env)
        return release_ios.release(self.root, part, dry_run, deps)

    def journal(self):
        return rj.Journal.load(rj.latest_run(self.root))

    def versions(self):
        data = config(self.root)
        return data["version"], data["bundle"]["iOS"]["bundleVersion"]


class ReleaseFlowTest(ReleaseTestCase):
    def test_success_bumps_and_uploads_once(self):
        old_version, old_build = self.versions()
        code = self.release("patch")

        self.assertEqual(code, release_ios.EXIT_OK, self.lines)
        self.assertNotEqual(self.versions(), (old_version, old_build))
        self.assertEqual(self.versions()[1], str(int(old_build) + 1))
        self.assertEqual(self.journal().state, "upload_succeeded")
        uploads = [a for a, _ in self.runner.commands("xcodebuild")]
        self.assertEqual(len(uploads), 2)  # one local export + exactly one upload
        self.assertIn(release_ios.DONE_NOTE, "\n".join(self.lines))
        moved = rj.latest_run(self.root) / "previous-build/old-marker.txt"
        self.assertTrue(moved.is_file())
        self.assertEqual(self.journal().state, "upload_succeeded")
        self.assertIn("android", self.journal().data)
        apk = self.root / self.journal().data["android"]["path"]
        self.assertTrue(apk.is_file())
        self.assertIn("Android APK:", "\n".join(self.lines))

    def test_android_failure_rolls_back_before_upload(self):
        old = self.versions()
        self.runner.android_code = 1
        code = self.release("patch")
        self.assertEqual(code, release_ios.EXIT_FAIL, self.lines)
        self.assertEqual(self.versions(), old)
        self.assertEqual(self.journal().state, "restored")
        self.assertNotIn("android", self.journal().data)
        uploads = [argv for argv in (call[0] for call in self.runner.calls)
                   if argv[:2] == ["xcodebuild", "-exportArchive"]]
        # Only the local export ran; the TestFlight upload never started.
        self.assertEqual(len(uploads), 1)

    def test_patch_from_fixture_values(self):
        self.assertEqual(self.release("patch", dry_run=True), 0)
        text = "\n".join(self.lines)
        version, build = self.versions()
        major, minor, patch = (int(x) for x in version.split("."))
        self.assertIn(f"{version} -> {major}.{minor}.{patch + 1}", text)
        self.assertIn(f"{build} -> {int(build) + 1}", text)
        self.assertIn(release_ios.PREFLIGHT_LIMIT_NOTE, self.lines)
        self.assertIn("trunk build --release", "\n".join(self.lines))
        self.assertIn("Android debug APK", "\n".join(self.lines))
        self.assertIn("prism-web", "\n".join(self.lines))
        self.assertIn(
            f"LATEST_APP_VERSION={release_ios.app_version.next_version(version, 'patch')}",
            "\n".join(self.lines),
        )

    def test_restricted_path_only_for_export_and_upload(self):
        self.assertEqual(self.release("minor"), 0)

        cargo_env = self.runner.commands("cargo")[0][1]
        self.assertIsNone(cargo_env)
        for _argv, env in self.runner.commands("xcodebuild"):
            self.assertEqual(env["PATH"], xc.SYSTEM_PATH)
        options = plistlib.loads((rj.latest_run(self.root) / "ExportOptions.upload.plist").read_bytes())
        self.assertIs(options["manageAppVersionAndBuildNumber"], False)
        self.assertEqual(options["method"], "app-store-connect")

    def test_dry_run_changes_nothing(self):
        before = tree_digest(self.root)
        api_config = (self.root.parent / "prism-api/wrangler.jsonc").read_text()

        self.assertEqual(self.release("major", dry_run=True), 0)

        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual((self.root.parent / "prism-api/wrangler.jsonc").read_text(), api_config)
        self.assertFalse((self.root / "target").exists())
        self.assertEqual(self.runner.commands("cargo"), [])
        self.assertFalse(any(argv[0] == "trunk" or argv[1] != "whoami"
                             for argv, _cwd in self.runner.worker_calls))

    def test_api_source_edits_block_real_release_before_bump(self):
        self.runner.api_dirty = " M src/adapters/openrouter.ts\n"
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn("src/adapters/openrouter.ts", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)
        self.assertIsNone(rj.latest_run(self.root))

    def test_missing_worker_auth_stops_before_bump(self):
        self.runner.auth_code = 1
        before = tree_digest(self.root)

        with self.assertRaises(rw.WorkerDeployError):
            self.release("patch")

        self.assertEqual(tree_digest(self.root), before)
        self.assertIsNone(rj.latest_run(self.root))
        self.assertEqual(self.runner.worker_calls[0][0][1], "whoami")

    def test_missing_trunk_stops_before_worker_auth(self):
        before = tree_digest(self.root)
        deps = release_ios.Deps(
            self.runner, self.lines.append,
            lambda tool: None if tool == "trunk" else f"/fake/{tool}",
            self.clock + timedelta(seconds=1),
        )

        with self.assertRaises(rj.ReleaseError) as ctx:
            release_ios.release(self.root, "patch", False, deps)

        self.assertIn("trunk", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual(self.runner.worker_calls, [])

    def test_missing_certificate_stops_before_any_change(self):
        self.runner.identity = "     0 valid identities found\n"
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn("Apple Distribution", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)
        self.assertIsNone(rj.latest_run(self.root))  # only the run lock file exists

    def test_held_run_lock_is_refused(self):
        import fcntl, os  # noqa: E401

        lock = self.root / release_ios.RELEASE_LOCK_REL
        lock.parent.mkdir(parents=True)
        fd = os.open(lock, os.O_RDWR | os.O_CREAT, 0o600)
        self.addCleanup(os.close, fd)
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        before = tree_digest(self.root)

        for dry_run in (False, True):
            with self.subTest(dry_run=dry_run):
                with self.assertRaises(rj.BumpError) as ctx:
                    self.release("patch", dry_run=dry_run)
                self.assertIn("lock", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)


class UploadOutcomeTest(ReleaseTestCase):
    def test_outcomes_never_roll_back(self):
        cases = {
            "upload_failed": (xc.Result(70, "error: something\n"), release_ios.EXIT_FAIL),
            "upload_rejected_duplicate": (
                xc.Result(0, "ERROR.ATTRIBUTE.INVALID.DUPLICATE -19232\n** EXPORT SUCCEEDED **\n"),
                release_ios.EXIT_FAIL),
            "upload_uncertain": (xc.Result(None, ""), release_ios.EXIT_UNCERTAIN),
        }
        for state, (result, exit_code) in cases.items():
            with self.subTest(state=state):
                _, build = self.versions()
                self.runner.upload_result = result

                self.assertEqual(self.release("patch"), exit_code)

                self.assertEqual(self.journal().state, state)
                self.assertEqual(self.versions()[1], str(int(build) + 1))
                self.assertNotIn("업로드 성공", self.lines[-2])

    def test_rerun_after_failure_bumps_again(self):
        version, build = self.versions()
        major, minor, patch = (int(x) for x in version.split("."))
        self.runner.upload_result = xc.Result(1, "fail\n")
        self.assertEqual(self.release("patch"), 1)
        self.runner.upload_result = UPLOAD_OK

        self.assertEqual(self.release("patch"), 0)

        self.assertEqual(self.versions(), (f"{major}.{minor}.{patch + 2}", str(int(build) + 2)))

    def test_classify_upload(self):
        ok = "Upload succeeded\n** EXPORT SUCCEEDED **\n"
        self.assertEqual(xc.classify_upload(xc.Result(0, ok)), "upload_succeeded")
        # A local export prints EXPORT SUCCEEDED too: never proof of upload.
        self.assertEqual(xc.classify_upload(xc.Result(0, "** EXPORT SUCCEEDED **\n")),
                         "upload_uncertain")
        self.assertEqual(xc.classify_upload(xc.Result(0, "Upload succeeded")), "upload_uncertain")
        self.assertEqual(xc.classify_upload(xc.Result(0, "bundle version must be higher")),
                         "upload_rejected_duplicate")
        self.assertEqual(xc.classify_upload(xc.Result(1, "-19241")), "upload_rejected_duplicate")
        self.assertEqual(xc.classify_upload(xc.Result(0, "no marker")), "upload_uncertain")
        self.assertEqual(xc.classify_upload(xc.Result(None, ok)), "upload_uncertain")
        self.assertEqual(xc.classify_upload(xc.Result(65, "boom")), "upload_failed")
        self.assertEqual(xc.classify_upload(xc.Result(65, ok)), "upload_failed")

    def test_main_rejects_unknown_part(self):
        with self.assertRaises(SystemExit), redirect_stderr(io.StringIO()):
            release_ios.main(["build"])


class WorkerDeploymentTest(ReleaseTestCase):
    def test_workers_deploy_only_after_successful_upload_in_order(self):
        old_version, _ = self.versions()
        new_version = release_ios.app_version.next_version(old_version, "patch")
        self.assertEqual(self.release("patch"), release_ios.EXIT_OK, self.lines)
        commands = [(argv, cwd) for argv, cwd in self.runner.worker_calls
                    if argv[1] != "whoami"]
        self.assertEqual([Path(argv[0]).name if argv[0] != "trunk" else "trunk"
                          for argv, _cwd in commands],
                         ["trunk", "wrangler", "wrangler"])
        upload = next(i for i, (argv, _env) in enumerate(self.runner.calls)
                      if argv[:2] == ["xcodebuild", "-exportArchive"]
                      and "ExportOptions.upload.plist" in " ".join(argv))
        first_worker = next(i for i, (argv, _env) in enumerate(self.runner.calls)
                            if argv[0] == "trunk")
        self.assertLess(upload, first_worker)
        self.assertEqual(commands[0][0], ["trunk", "build", "--release"])
        self.assertIn("--config", commands[1][0])
        self.assertEqual(commands[2][0][-1], "deploy")
        api_config = (self.root.parent / "prism-api/wrangler.jsonc").read_text()
        self.assertIn(f'"LATEST_APP_VERSION":"{new_version}"', api_config)
        self.assertEqual(self.journal().data["worker_deployment"]["status"], "succeeded")

    def test_worker_deploy_failure_is_distinct_and_never_rolls_back(self):
        _, old_build = self.versions()
        self.runner.worker_failure = "web_deploy"

        self.assertEqual(self.release("patch"), release_ios.EXIT_WORKER_DEPLOY_FAIL)

        self.assertEqual(self.versions()[1], str(int(old_build) + 1))
        self.assertEqual(self.journal().state, "upload_succeeded")
        outcome = self.journal().data["worker_deployment"]
        self.assertEqual(outcome["status"], "failed")
        self.assertEqual(outcome["failed_step"], "web_deploy")
        self.assertIn("trunk build --release", "\n".join(outcome["manual_commands"]))
        self.assertTrue((rj.latest_run(self.root) / "previous-build/old-marker.txt").is_file())

    def test_worker_deploy_failure_is_not_attempted_when_upload_fails(self):
        self.runner.upload_result = xc.Result(1, "upload failed\n")

        self.assertEqual(self.release("patch"), release_ios.EXIT_FAIL)

        self.assertEqual(self.runner.worker_calls, [
            ([self.runner.worker_calls[0][0][0], "whoami", "--account",
              "dc198a113e8dcc39c2258f8fbddecb99", "--json"],
             self.root.parent / "prism-api")
        ])
        self.assertNotIn("worker_deployment", self.journal().data)


class LatestAppVersionEditTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.config = Path(self.tmp.name) / "wrangler.jsonc"

    def test_updates_exact_semver_variable_only(self):
        original = '{\n  "vars": {"LATEST_APP_VERSION": "0.3.3", "OTHER": "same"}\n}\n'
        self.config.write_text(original, encoding="utf-8")

        self.assertEqual(rw.set_latest_app_version(self.config, "0.4.0"), ("0.3.3", "0.4.0"))

        self.assertEqual(self.config.read_text(), original.replace('"0.3.3"', '"0.4.0"'))

    def test_rejects_duplicate_missing_or_invalid_version_without_writing(self):
        for text, version, expected in (
            ('{"vars":{"LATEST_APP_VERSION":"0.3.3"},"other":"LATEST_APP_VERSION":"0.3.3"}',
             "0.4.0", "정확히 하나"),
            ('{"vars":{"LATEST_APP_VERSION":"v0.3"}}', "0.4.0", "현재 LATEST_APP_VERSION"),
            ('{"vars":{"LATEST_APP_VERSION":"0.3.3"}}', "0.4", "새 앱 버전"),
        ):
            with self.subTest(expected=expected):
                self.config.write_text(text, encoding="utf-8")
                with self.assertRaises(rw.WorkerDeployError) as ctx:
                    rw.set_latest_app_version(self.config, version)
                self.assertIn(expected, str(ctx.exception))
                self.assertEqual(self.config.read_text(), text)


if __name__ == "__main__":
    unittest.main()
