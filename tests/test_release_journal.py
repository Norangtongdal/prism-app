"""Tests for scripts/release_journal.py: snapshot, restore, crash recovery."""

import stat
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "tests"))

import bump_app_version  # noqa: E402
import bump_ios_build_number  # noqa: E402
import release_fs as fs  # noqa: E402
import release_journal as rj  # noqa: E402
import release_xcode as xc  # noqa: E402
import release_restore as rr  # noqa: E402
import release_ios  # noqa: E402
from test_release_ios import FakeRunner, ReleaseTestCase, make_repo, tree_digest  # noqa: E402


def interrupted_run(root: Path, state: str) -> rj.Journal:
    """Simulate a run killed (SIGKILL) right after reaching ``state``."""
    run_dir = rj.create_run_dir(root, "patch", datetime(2026, 1, 1, tzinfo=timezone.utc))
    journal = rj.Journal(run_dir, {})
    journal.update("preflight")
    rj.take_snapshot(root, journal)
    rj.move_build_dir_aside(root, journal)
    bump_app_version.bump_app_version(root, "patch")
    bump_ios_build_number.bump_build_number(root)
    rj.record_expected(root, journal, state)
    return journal


class SnapshotTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = make_repo(Path(tmp.name))

    def test_restore_is_byte_exact_with_modes(self):
        target = self.root / "Cargo.toml"
        target.chmod(0o640)
        before = tree_digest(self.root)
        journal = interrupted_run(self.root, "bumped")
        self.assertNotEqual(tree_digest(self.root), before)

        self.assertEqual(rr.rollback(self.root, journal), [])

        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual(target.stat().st_mode & 0o777, 0o640)
        self.assertTrue((self.root / rj.BUILD_DIR_REL / "old-marker.txt").is_file())
        self.assertEqual(journal.state, "restored")

    def test_restore_reports_failed_files(self):
        journal = interrupted_run(self.root, "bumped")
        (journal.run_dir / "snapshot" / "Cargo.toml").write_text("tampered\n")

        failed = rr.restore_snapshot(self.root, journal.run_dir, journal.data["snapshot"])

        self.assertEqual(len(failed), 1)
        self.assertIn("Cargo.toml", failed[0])

    def test_journal_records_hashes_and_history(self):
        journal = interrupted_run(self.root, "bumped")
        data = rj.Journal.load(journal.run_dir).data

        self.assertEqual(data["history"], ["preflight", "snapshotted", "bumped"])
        self.assertIn("src-tauri/gen/apple/prism.xcodeproj/project.pbxproj", data["snapshot"])
        self.assertNotEqual(
            data["expected_hashes"]["Cargo.toml"], data["snapshot"]["Cargo.toml"]["sha256"]
        )
        self.assertEqual(data["build_move"], "done")


class RollbackTest(ReleaseTestCase):
    def assert_restored(self, before):
        self.assertEqual(tree_digest(self.root), before)
        self.assertIn("uncommitted-marker", (self.root / "src-tauri/gen/apple/project.yml").read_text())
        self.assertEqual(self.journal().state, "restored")

    def test_failures_before_upload_restore_bytes_and_build_dir(self):
        scenarios = {
            "archive_verify": lambda r: r.archive_info.update(CFBundleVersion="999"),
            "export_fail": lambda r: setattr(r, "export_code", 70),
            "ipa_verify": lambda r: r.ipa_info.update(ITSAppUsesNonExemptEncryption=True),
            "ctrl_c": lambda r: setattr(r, "archive_raises", KeyboardInterrupt()),
        }
        for name, arm in scenarios.items():
            with self.subTest(name=name):
                self.runner = FakeRunner(self.root)
                arm(self.runner)
                before = tree_digest(self.root)

                self.assertEqual(self.release("patch"), release_ios.EXIT_FAIL)

                self.assert_restored(before)
                uploads = [a for a, _ in self.runner.commands("xcodebuild")
                           if "ExportOptions.upload.plist" in " ".join(a)]
                self.assertEqual(uploads, [])
                self.assertTrue((rj.latest_run(self.root) / "failed-build").is_dir()
                                or name == "ctrl_c")


class CrashRecoveryTest(ReleaseTestCase):
    def test_matching_hashes_restore_then_exit(self):
        before = tree_digest(self.root)
        journal = interrupted_run(self.root, "built")

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn("이전 중단 실행을 복원했습니다. 다시 실행하세요", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual(rj.Journal.load(journal.run_dir).state, "restored")
        self.assertEqual(self.runner.calls, [])

    def test_mismatched_hashes_write_nothing(self):
        journal = interrupted_run(self.root, "exported")
        cargo = self.root / "Cargo.toml"
        cargo.write_text(cargo.read_text() + "# edited after crash\n")
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn("자동 복원하지 않았습니다", str(ctx.exception))
        self.assertIn(str(journal.run_dir / "snapshot"), str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual(rj.Journal.load(journal.run_dir).state, "exported")

    def test_dry_run_never_restores(self):
        journal = interrupted_run(self.root, "bumped")
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError):
            self.release("patch", dry_run=True)

        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual(rj.Journal.load(journal.run_dir).state, "bumped")

    def test_upload_started_becomes_uncertain_and_bumps_again(self):
        journal = interrupted_run(self.root, "exported")
        journal.update("upload_started")
        _, build = self.versions()

        self.assertEqual(self.release("patch"), 0)

        self.assertEqual(rj.Journal.load(journal.run_dir).state, "upload_uncertain")
        self.assertEqual(self.versions()[1], str(int(build) + 1))
        self.assertEqual(self.journal().state, "upload_succeeded")

    def test_restore_failed_blocks_until_resolved(self):
        journal = interrupted_run(self.root, "bumped")
        journal.update("restore_failed")
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn(rj.RESOLVED_NAME, str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)


class RunnerLogTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)

    def test_log_is_private_and_not_echoed(self):
        log = self.dir / "cmd.log"
        argv = [sys.executable, "-c", "print('secret-ish output')"]

        result = xc.subprocess_runner(argv, self.dir, None, log, 30)

        self.assertEqual(result.returncode, 0)
        self.assertIn("secret-ish output", result.output)
        self.assertEqual(stat.S_IMODE(log.stat().st_mode), 0o600)

    def test_preplanted_log_symlink_is_refused(self):
        victim = self.dir / "victim.txt"
        victim.write_text("keep\n", encoding="utf-8")
        log = self.dir / "cmd.log"
        log.symlink_to(victim)

        with self.assertRaises(OSError):
            xc.subprocess_runner([sys.executable, "-c", "print(1)"], self.dir, None, log, 30)

        self.assertEqual(victim.read_text(encoding="utf-8"), "keep\n")

    def test_sanitize_strips_terminal_escapes(self):
        self.assertEqual(fs.sanitize("a\x1b[2Jb\x07c\n"), "a[2Jbc\n")
        self.assertTrue(fs.sanitize("x" * 600).endswith("…"))


class RollbackIOErrorTest(ReleaseTestCase):
    def test_io_error_during_rollback_marks_restore_failed_and_blocks(self):
        import release_restore as restore_mod

        self.runner.export_code = 70  # export fails after archive -> rollback
        real_write = restore_mod.atomic_write
        calls = {"n": 0}

        def flaky(path, text, mode):
            calls["n"] += 1
            if calls["n"] == 2:
                raise OSError(5, "Input/output error")
            real_write(path, text, mode)

        restore_mod.atomic_write = flaky
        self.addCleanup(setattr, restore_mod, "atomic_write", real_write)

        self.assertEqual(self.release("patch"), release_ios.EXIT_FAIL)

        journal = self.journal()
        self.assertEqual(journal.state, "restore_failed")
        self.assertTrue(journal.data["restore_failures"])
        self.assertTrue(any("복원 실패" in line for line in self.lines))
        restore_mod.atomic_write = real_write
        after_failure = tree_digest(self.root)
        cargo_calls = len(self.runner.commands("cargo"))

        for dry_run in (True, False):
            with self.subTest(dry_run=dry_run), self.assertRaises(rj.ReleaseError) as ctx:
                self.release("patch", dry_run=dry_run)
            self.assertIn("복원이 실패", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), after_failure)
        self.assertEqual(len(self.runner.commands("cargo")), cargo_calls)
        self.assertEqual(rj.Journal.load(journal.run_dir).state, "restore_failed")


if __name__ == "__main__":
    unittest.main()
