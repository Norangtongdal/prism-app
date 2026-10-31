"""Adversarial tests: tampered journals, symlinks, path escape, permissions,
consecutive interruptions, and upload-marker strictness."""

import json
import shutil
import stat
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(ROOT / "tests"))

import release_fs as fs  # noqa: E402
import release_ios  # noqa: E402
import release_journal as rj  # noqa: E402
import release_restore as rr  # noqa: E402
import release_xcode as xc  # noqa: E402
from test_release_ios import FakeRunner, ReleaseTestCase, tree_digest  # noqa: E402
from test_release_journal import interrupted_run  # noqa: E402


def tamper(journal: rj.Journal, mutate) -> None:
    data = json.loads(journal.path.read_text(encoding="utf-8"))
    mutate(data)
    journal.path.write_text(json.dumps(data), encoding="utf-8")


class UploadMarkerTest(ReleaseTestCase):
    def test_export_succeeded_alone_is_uncertain_not_success(self):
        self.runner.upload_result = xc.Result(0, "** EXPORT SUCCEEDED **\n")

        self.assertEqual(self.release("patch"), release_ios.EXIT_UNCERTAIN)

        self.assertEqual(self.journal().state, "upload_uncertain")
        self.assertNotIn(release_ios.DONE_NOTE, "\n".join(self.lines))

    def test_interrupt_during_upload_is_uncertain_and_kept(self):
        _, build = self.versions()
        original = self.runner.export

        def export(argv):
            if "ExportOptions.upload.plist" in " ".join(argv):
                raise KeyboardInterrupt
            return original(argv)

        self.runner.export = export

        self.assertEqual(self.release("patch"), release_ios.EXIT_UNCERTAIN)

        self.assertEqual(self.journal().state, "upload_uncertain")
        self.assertEqual(self.versions()[1], str(int(build) + 1))


class ConsecutiveInterruptionTest(ReleaseTestCase):
    def test_older_upload_started_is_not_hidden_by_newer_run(self):
        older = interrupted_run(self.root, "exported")
        older.update("upload_started")
        self.assertEqual(self.release("patch"), 0)  # newer run completes
        # Simulate the older journal still pending (e.g. a crash mid-update).
        older.update("upload_started")

        self.assertEqual(self.release("patch"), 0)

        self.assertEqual(rj.Journal.load(older.run_dir).state, "upload_uncertain")

    def test_upload_started_then_interrupted_run_marks_and_restores(self):
        older = interrupted_run(self.root, "exported")
        older.update("upload_started")
        before = tree_digest(self.root)
        newer = interrupted_run(self.root, "bumped")

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn("다시 실행하세요", str(ctx.exception))
        self.assertEqual(rj.Journal.load(older.run_dir).state, "upload_uncertain")
        self.assertEqual(rj.Journal.load(newer.run_dir).state, "restored")
        self.assertEqual(tree_digest(self.root), before)

    def test_two_interrupted_runs_write_nothing(self):
        first = interrupted_run(self.root, "bumped")
        second = interrupted_run(self.root, "bumped")
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn("여러 개", str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)
        self.assertEqual(rj.Journal.load(first.run_dir).state, "bumped")
        self.assertEqual(rj.Journal.load(second.run_dir).state, "bumped")

    def test_older_restore_failed_blocks_later_runs(self):
        older = interrupted_run(self.root, "bumped")
        older.update("restore_failed")
        self.runner.upload_result = xc.Result(1, "fail\n")
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError):
            self.release("patch")

        self.assertEqual(tree_digest(self.root), before)

    def test_resolved_journal_is_skipped(self):
        older = interrupted_run(self.root, "bumped")
        older.update("restore_failed")
        rr.rollback(self.root, rj.Journal.load(older.run_dir))  # manual cleanup stand-in
        older.path.rename(older.run_dir / rj.RESOLVED_NAME)

        self.assertEqual(self.release("patch"), 0)


class TamperedJournalTest(ReleaseTestCase):
    def assert_refused(self, mutate, needle):
        journal = interrupted_run(self.root, "bumped")
        tamper(journal, mutate)
        before = tree_digest(self.root)

        with self.assertRaises(rj.ReleaseError) as ctx:
            self.release("patch")

        self.assertIn(needle, str(ctx.exception))
        self.assertEqual(tree_digest(self.root), before)

    def test_non_whitelisted_target_is_refused(self):
        def add_escape(data):
            entry = dict(data["snapshot"]["Cargo.toml"])
            for rel in ("../outside.txt", "src/app.rs", "/etc/hosts"):
                data["snapshot"][rel] = entry
                data["expected_hashes"][rel] = None
        self.assert_refused(add_escape, "non-whitelisted")

    def test_missing_required_target_is_refused(self):
        def drop(data):
            del data["snapshot"]["Cargo.toml"]
            del data["expected_hashes"]["Cargo.toml"]
        self.assert_refused(drop, "missing required")

    def test_bad_digest_mode_and_state_are_refused(self):
        cases = {
            "invalid sha256": lambda d: d["snapshot"]["Cargo.toml"].update(sha256="x" * 64),
            "invalid mode": lambda d: d["snapshot"]["Cargo.toml"].update(mode=0o4755),
            "unknown journal state": lambda d: d.update(state="pwned"),
            "build_move": lambda d: d.update(build_move="../../x"),
        }
        for needle, mutate in cases.items():
            with self.subTest(needle=needle):
                self.setUp()
                self.assert_refused(mutate, needle)

    def test_non_json_and_oversized_journal_are_refused(self):
        journal = interrupted_run(self.root, "bumped")
        journal.path.write_bytes(b"\x00not json")
        with self.assertRaises(rj.ReleaseError):
            self.release("patch")
        journal.path.write_bytes(b" " * (rj.MAX_JOURNAL_BYTES + 1))
        with self.assertRaises(rj.ReleaseError):
            self.release("patch")


class SymlinkTest(ReleaseTestCase):
    def outside(self, name="victim.txt"):
        victim = self.root.parent / name
        victim.write_text("do not touch\n", encoding="utf-8")
        return victim

    def test_snapshot_copy_symlink_blocks_every_write(self):
        journal = interrupted_run(self.root, "bumped")
        copy = journal.run_dir / "snapshot" / "Cargo.toml"
        copy.unlink()
        copy.symlink_to(self.outside())
        bumped = tree_digest(self.root)

        failed = rr.restore_snapshot(self.root, journal.run_dir, journal.data["snapshot"])

        self.assertTrue(any("Cargo.toml" in f for f in failed))
        self.assertEqual(tree_digest(self.root), bumped)  # nothing restored partially

    def test_repo_target_symlink_blocks_recovery(self):
        journal = interrupted_run(self.root, "bumped")
        victim = self.outside()
        target = self.root / "src-tauri/Cargo.toml"
        target.unlink()
        target.symlink_to(victim)

        with self.assertRaises(rj.BumpError):
            self.release("patch")

        self.assertEqual(victim.read_text(encoding="utf-8"), "do not touch\n")
        self.assertEqual(rj.Journal.load(journal.run_dir).state, "bumped")

    def test_journal_symlink_is_refused(self):
        journal = interrupted_run(self.root, "bumped")
        real = self.root.parent / "journal-real.json"
        journal.path.rename(real)
        journal.path.symlink_to(real)

        with self.assertRaises(rj.ReleaseError):
            self.release("patch")

    def test_symlinked_run_entry_and_base_are_refused(self):
        elsewhere = self.root.parent / "elsewhere"
        elsewhere.mkdir()
        base = self.root / rj.RUN_DIR_REL
        base.mkdir(parents=True)
        (base / "20260101T000000000000Z-patch").symlink_to(elsewhere)
        with self.assertRaises(fs.UnsafePathError):
            self.release("patch")
        (base / "20260101T000000000000Z-patch").unlink()
        shutil.rmtree(base)
        base.symlink_to(elsewhere, target_is_directory=True)
        with self.assertRaises(rj.BumpError):
            self.release("patch")
        self.assertEqual(list(elsewhere.iterdir()), [])

    def test_symlinked_build_dir_is_refused_before_changes(self):
        build = self.root / rj.BUILD_DIR_REL
        moved = self.root.parent / "build-elsewhere"
        build.rename(moved)
        build.symlink_to(moved, target_is_directory=True)
        before = tree_digest(self.root)

        with self.assertRaises(fs.UnsafePathError):
            self.release("patch")

        self.assertEqual(tree_digest(self.root), before)
        self.assertIsNone(rj.latest_run(self.root))

    def test_symlinked_archive_or_ipa_rolls_back(self):
        for kind in ("archive", "ipa"):
            with self.subTest(kind=kind):
                self.setUp()
                self.runner = SymlinkingRunner(self.root, kind)
                before = tree_digest(self.root)

                self.assertEqual(self.release("patch"), release_ios.EXIT_FAIL)

                self.assertEqual(tree_digest(self.root), before)
                self.assertEqual(self.journal().state, "restored")


class SymlinkingRunner(FakeRunner):
    """Produces a symlinked archive dir or IPA instead of real outputs."""

    def __init__(self, root, kind):
        super().__init__(root)
        self.kind = kind

    def archive(self):
        result = super().archive()
        if self.kind == "archive":
            archive = self.root / xc.ARCHIVE_REL
            aside = self.root.parent / "archive-elsewhere"
            archive.rename(aside)
            archive.symlink_to(aside, target_is_directory=True)
        return result

    def export(self, argv):
        result = super().export(argv)
        if self.kind == "ipa" and "ExportOptions.export.plist" in " ".join(argv):
            ipa = Path(argv[argv.index("-exportPath") + 1]) / "prism.ipa"
            aside = self.root.parent / "elsewhere.ipa"
            ipa.rename(aside)
            ipa.symlink_to(aside)
        return result


class PermissionTest(ReleaseTestCase):
    def test_run_dir_journal_snapshot_and_options_are_owner_only(self):
        self.assertEqual(self.release("patch"), 0)
        run_dir = rj.latest_run(self.root)

        self.assertEqual(stat.S_IMODE(run_dir.stat().st_mode), 0o700)
        self.assertEqual(stat.S_IMODE((self.root / rj.RUN_DIR_REL).stat().st_mode), 0o700)
        for path in [run_dir / rj.JOURNAL_NAME, run_dir / "ExportOptions.upload.plist",
                     *(p for p in (run_dir / "snapshot").rglob("*") if p.is_file())]:
            with self.subTest(path=path.name):
                self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o600)


if __name__ == "__main__":
    unittest.main()
