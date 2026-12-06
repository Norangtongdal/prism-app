"""Tests for scripts/bump_ios_build_number.py (iOS build number bump)."""

import json
import os
import plistlib
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "bump_ios_build_number.py"

CONFIG_REL = "src-tauri/tauri.conf.json"
YML_REL = "src-tauri/gen/apple/project.yml"
PLIST_REL = "src-tauri/gen/apple/prism_iOS/Info.plist"
SYNCED_FILES = (CONFIG_REL, YML_REL, PLIST_REL)

PLIST_VALUE_RE = re.compile(r"(<key>CFBundleVersion</key>\s*<string>)[^<]*(</string>)")


def read_plist(path: Path) -> dict:
    with path.open("rb") as stream:
        return plistlib.load(stream)


class IOSBuildNumberBumpTest(unittest.TestCase):
    """Run the bump script against a disposable copy of the synced files."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "repo"
        for rel in SYNCED_FILES:
            dst = self.root / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / rel, dst)

        # The bump is relative to the build number the repo currently ships, so
        # the release bumps (f995477 aligned the manifests at build 30) must not
        # break these assertions.
        self.start = self.config_value()
        self.bumped = str(int(self.start) + 1)

    def run_script(self) -> subprocess.CompletedProcess:
        return subprocess.run(
            [sys.executable, str(SCRIPT), "--root", str(self.root)],
            capture_output=True,
            text=True,
            check=False,
        )

    def config_value(self) -> object:
        config = json.loads((self.root / CONFIG_REL).read_text(encoding="utf-8"))
        return config["bundle"]["iOS"]["bundleVersion"]

    def yml_version(self) -> str:
        text = (self.root / YML_REL).read_text(encoding="utf-8")
        for line in text.splitlines():
            if line.strip().startswith("CFBundleVersion:"):
                return line.split(":", 1)[1].strip().strip('"')
        self.fail("CFBundleVersion line missing in project.yml")

    def plist_value(self, key: str) -> str:
        return str(read_plist(self.root / PLIST_REL)[key])

    def set_config_value(self, value: object) -> None:
        path = self.root / CONFIG_REL
        config = json.loads(path.read_text(encoding="utf-8"))
        config["bundle"]["iOS"]["bundleVersion"] = value
        path.write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8")

    def set_generated_values(self, value: str) -> None:
        """Force the generated copies to ``value`` (for sync/limit tests)."""
        yml = self.root / YML_REL
        yml.write_text(
            re.sub(r'CFBundleVersion: "[^"]*"', f'CFBundleVersion: "{value}"',
                   yml.read_text(encoding="utf-8"), count=1),
            encoding="utf-8",
        )
        plist = self.root / PLIST_REL
        plist.write_text(
            PLIST_VALUE_RE.sub(
                lambda m: f"{m.group(1)}{value}{m.group(2)}",
                plist.read_text(encoding="utf-8"), count=1,
            ),
            encoding="utf-8",
        )

    def assert_all_unchanged(self) -> None:
        self.assertEqual(self.config_value(), self.start)
        self.assertEqual(self.yml_version(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    def test_bump_increments_build_number_by_one(self):
        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.config_value(), self.bumped)
        self.assertEqual(self.yml_version(), self.bumped)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.bumped)
        self.assertIn(f"{self.start} -> {self.bumped}", result.stdout)
        self.assertEqual(list(self.root.rglob("*.bump-tmp")), [])

    def test_bump_keeps_marketing_version_and_syncs_generated_files(self):
        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        config = json.loads((self.root / CONFIG_REL).read_text(encoding="utf-8"))
        marketing = config["version"]
        self.assertEqual(self.plist_value("CFBundleShortVersionString"), marketing)
        yml_text = (self.root / YML_REL).read_text(encoding="utf-8")
        self.assertIn(f"CFBundleShortVersionString: {marketing}", yml_text)
        self.assertIn(f'CFBundleVersion: "{self.bumped}"', yml_text)

    def test_repeated_bumps_increment_stepwise(self):
        self.assertEqual(self.run_script().returncode, 0)
        self.assertEqual(self.run_script().returncode, 0)

        self.assertEqual(self.config_value(), str(int(self.start) + 2))
        self.assertEqual(self.plist_value("CFBundleVersion"), str(int(self.start) + 2))

    def test_rejects_non_numeric_current_value(self):
        self.set_config_value("0.2.0")

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("bundleVersion", result.stderr)
        # config keeps its own (invalid) value; generated files untouched.
        self.assertEqual(self.config_value(), "0.2.0")
        self.assertEqual(self.yml_version(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    def test_rejects_non_string_value(self):
        self.set_config_value(1)

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        # config keeps its own (invalid) value; generated files untouched.
        self.assertEqual(self.config_value(), 1)
        self.assertEqual(self.yml_version(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    def test_rejects_missing_key_without_touching_any_file(self):
        path = self.root / CONFIG_REL
        config = json.loads(path.read_text(encoding="utf-8"))
        del config["bundle"]["iOS"]["bundleVersion"]
        path.write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8")

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("bundleVersion", result.stderr)
        self.assertEqual(self.yml_version(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    def test_failure_leaves_no_partial_writes(self):
        yml = self.root / YML_REL
        yml.write_text("name: prism\n", encoding="utf-8")  # drop CFBundleVersion line

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("CFBundleVersion", result.stderr)
        # yml deliberately lacks a CFBundleVersion line; check the others.
        self.assertEqual(self.config_value(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    def test_rejects_duplicate_cf_bundle_version_in_yml(self):
        yml = self.root / YML_REL
        text = yml.read_text(encoding="utf-8")
        # project.yml has no trailing newline; keep the duplicate on its own line.
        yml.write_text(text + '\n        CFBundleVersion: "1"\n', encoding="utf-8")

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("exactly one", result.stderr)
        self.assert_all_unchanged()

    def test_rejects_duplicate_cf_bundle_version_in_plist(self):
        plist = self.root / PLIST_REL
        text = plist.read_text(encoding="utf-8")
        duplicate = "<key>CFBundleVersion</key>\n\t<string>9</string>\n"
        plist.write_text(text.replace("</dict>", f"{duplicate}</dict>", 1), encoding="utf-8")

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("exactly one", result.stderr)
        # The injected duplicate makes plistlib read the last value, so only
        # the untouched files can be asserted here.
        self.assertEqual(self.config_value(), self.start)
        self.assertEqual(self.yml_version(), self.start)

    def test_rejects_out_of_sync_generated_value(self):
        self.set_config_value("5")

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("out of sync", result.stderr)
        # config keeps its own (unbumped) value; generated files untouched.
        self.assertEqual(self.config_value(), "5")
        self.assertEqual(self.yml_version(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    def test_rejects_symlinked_target(self):
        outside = self.root / "outside.plist"
        outside.write_text("keep me\n", encoding="utf-8")
        plist = self.root / PLIST_REL
        plist.unlink()
        plist.symlink_to(outside)

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("symlink", result.stderr)
        self.assertEqual(outside.read_text(encoding="utf-8"), "keep me\n")
        self.assertEqual(self.config_value(), self.start)

    def test_rejects_build_number_over_limit(self):
        self.set_config_value("9999999999")

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("sanity limit", result.stderr)
        self.assertEqual(self.config_value(), "9999999999")

    def test_rejects_absurdly_long_digit_string(self):
        # Past Python's 4300-digit int-str limit this used to escape as a raw
        # ValueError traceback instead of the script's clear error line.
        self.set_config_value("9" * 5000)

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("sanity limit", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertNotIn("ValueError", result.stderr)
        # config keeps its own (invalid) value; generated files untouched.
        self.assertEqual(self.yml_version(), self.start)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.start)

    @unittest.skipUnless(sys.platform == "darwin", "fcntl.flock is POSIX-only")
    def test_overlapping_bumps_exactly_one_wins(self):
        """Two real subprocesses contend for the real lock; exactly one may bump.

        Deterministic handshake instead of a sleep: the holder process signals
        READY from inside its first write (so it provably holds the flock),
        then blocks on stdin. Only then is the contender started; it runs the
        unmodified bump and must hit the held lock. The holder is released
        after the contender has exited.
        """
        wrapper = self.root / "held_bump.py"
        wrapper.write_text(
            "import sys\n"
            f"sys.path.insert(0, {str(SCRIPT.parent)!r})\n"
            "import bump_ios_build_number as bump\n"
            "if sys.argv[1] == 'holder':\n"
            "    real = bump.atomic_write\n"
            "    def held(path, text, mode):\n"
            "        if not held.signalled:\n"
            "            held.signalled = True\n"
            "            sys.stdout.write('READY\\n')\n"
            "            sys.stdout.flush()\n"
            "            sys.stdin.readline()  # wait for the test to release us\n"
            "        real(path, text, mode)\n"
            "    held.signalled = False\n"
            "    bump.atomic_write = held\n"
            f"sys.exit(bump.main(['--root', {str(self.root)!r}]))\n",
            encoding="utf-8",
        )

        def spawn(role: str) -> subprocess.Popen:
            return subprocess.Popen(
                [sys.executable, str(wrapper), role],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )

        holder = spawn("holder")
        self.addCleanup(holder.kill)
        ready = holder.stdout.readline()  # blocks until the lock is held
        self.assertEqual(ready, "READY\n", holder.stderr.read() if not ready else ready)

        contender = spawn("contender")
        self.addCleanup(contender.kill)
        contender_out = contender.communicate(timeout=60)

        holder_rest, holder_err = holder.communicate(input="go\n", timeout=60)
        outputs = [(ready + holder_rest, holder_err), contender_out]
        codes = [holder.returncode, contender.returncode]

        self.assertEqual(codes.count(0), 1, outputs)
        self.assertEqual(codes.count(1), 1)
        self.assertEqual(codes, [0, 1], outputs)  # the lock holder wins
        self.assertIn("lock", outputs[codes.index(1)][1])
        self.assertEqual(self.config_value(), self.bumped)
        self.assertEqual(self.plist_value("CFBundleVersion"), self.bumped)

    def test_bump_at_the_limit_boundary_succeeds(self):
        self.set_config_value("9999999998")
        self.set_generated_values("9999999998")

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.config_value(), "9999999999")
        self.assertEqual(self.plist_value("CFBundleVersion"), "9999999999")

    @unittest.skipUnless(sys.platform == "darwin", "os.chflags is BSD/macOS only")
    def test_write_failure_rolls_back_replaced_files(self):
        plist = self.root / PLIST_REL
        os.chflags(plist, stat.UF_IMMUTABLE)
        self.addCleanup(os.chflags, plist, 0)

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("write failed", result.stderr)
        self.assert_all_unchanged()
        self.assertEqual(list(self.root.rglob("*.bump-tmp")), [])

    @unittest.skipUnless(sys.platform == "darwin", "fcntl.flock is POSIX-only")
    def test_concurrent_run_is_excluded_by_lock(self):
        import fcntl

        lock_path = self.root / ".bump-ios-build-number.lock"
        fd = os.open(lock_path, os.O_RDWR | os.O_CREAT, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)

            result = self.run_script()

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("lock", result.stderr)
            self.assert_all_unchanged()
        finally:
            fcntl.flock(fd, fcntl.LOCK_UN)
            os.close(fd)

    @unittest.skipUnless(sys.platform == "darwin", "fcntl.flock is POSIX-only")
    def test_lock_survives_config_replacement_mid_run(self):
        """Reproduce the post-replace race: the exclusion must not weaken.

        The old design locked the config file's inode, which os.replace swaps
        out, so a second run could acquire the lock on the new inode. The
        dedicated lock file keeps one stable inode, so exclusion persists
        even while the config file is replaced underneath the held lock.
        """
        import fcntl

        lock_path = self.root / ".bump-ios-build-number.lock"
        fd = os.open(lock_path, os.O_RDWR | os.O_CREAT, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)

            replacement = self.root / "replacement.json"
            replacement.write_text(
                (ROOT / CONFIG_REL).read_text(encoding="utf-8"), encoding="utf-8"
            )
            os.replace(replacement, self.root / CONFIG_REL)

            result = self.run_script()

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("lock", result.stderr)
            self.assertEqual(self.plist_value("CFBundleVersion"), self.start)
        finally:
            fcntl.flock(fd, fcntl.LOCK_UN)
            os.close(fd)

    @unittest.skipUnless(sys.platform == "darwin", "fcntl.flock is POSIX-only")
    def test_lock_file_inode_is_stable_across_runs(self):
        import fcntl

        lock_path = self.root / ".bump-ios-build-number.lock"
        fd = os.open(lock_path, os.O_RDWR | os.O_CREAT, 0o600)
        os.write(fd, b"marker")
        os.close(fd)
        inode_before = os.stat(lock_path).st_ino

        first = self.run_script()
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertEqual(self.run_script().returncode, 0)

        self.assertEqual(os.stat(lock_path).st_ino, inode_before)
        with open(lock_path, "rb") as stream:
            self.assertEqual(stream.read(), b"marker")

    def test_fixed_temp_name_cannot_truncate_symlink_victim(self):
        victim = self.root / "victim.txt"
        victim.write_text("do not truncate\n", encoding="utf-8")
        legacy_tmp = (self.root / PLIST_REL).with_name("Info.plist.bump-tmp")
        legacy_tmp.symlink_to(victim)

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(victim.read_text(encoding="utf-8"), "do not truncate\n")
        self.assertEqual(self.plist_value("CFBundleVersion"), self.bumped)

    def test_rejects_symlinked_parent_directory(self):
        real = self.root / "src-tauri/gen/apple/prism_iOS"
        moved = self.root / "prism_iOS_moved_aside"
        real.rename(moved)
        real.symlink_to(moved, target_is_directory=True)

        result = self.run_script()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("symlink", result.stderr)
        self.assertEqual(self.config_value(), self.start)
        self.assertEqual(self.yml_version(), self.start)

    def test_keyboard_interrupt_rolls_back(self):
        sys.path.insert(0, str(SCRIPT.parent))
        import bump_ios_build_number as bump

        real_write = bump.atomic_write
        calls = {"count": 0}

        def flaky_write(path, text, mode):
            calls["count"] += 1
            if calls["count"] == 2:
                raise KeyboardInterrupt
            real_write(path, text, mode)

        bump.atomic_write = flaky_write
        self.addCleanup(setattr, bump, "atomic_write", real_write)

        with self.assertRaises(KeyboardInterrupt):
            bump.bump_build_number(self.root)

        self.assert_all_unchanged()
        self.assertEqual(list(self.root.rglob("*.bump-tmp")), [])


if __name__ == "__main__":
    unittest.main()
