"""Tests for scripts/bump_app_version.py (app marketing version bump)."""

import hashlib
import json
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
SCRIPT = SCRIPTS / "bump_app_version.py"
BUILD_SCRIPT = SCRIPTS / "bump_ios_build_number.py"
sys.path.insert(0, str(SCRIPTS))

import bump_app_version as bav  # noqa: E402

CONFIG_REL = "src-tauri/tauri.conf.json"
YML_REL = "src-tauri/gen/apple/project.yml"
PLIST_REL = "src-tauri/gen/apple/prism_iOS/Info.plist"
VERSION_FILES = ("Cargo.toml", "src-tauri/Cargo.toml", CONFIG_REL, YML_REL, PLIST_REL)


def current_version() -> str:
    return json.loads((ROOT / CONFIG_REL).read_text(encoding="utf-8"))["version"]


def digests(root: Path) -> dict:
    return {rel: hashlib.sha256((root / rel).read_bytes()).hexdigest() for rel in VERSION_FILES}


class NextVersionTest(unittest.TestCase):
    def test_rules_reset_lower_parts(self):
        self.assertEqual(bav.next_version("0.2.0", "major"), "1.0.0")
        self.assertEqual(bav.next_version("0.2.0", "minor"), "0.3.0")
        self.assertEqual(bav.next_version("0.2.0", "patch"), "0.2.1")
        self.assertEqual(bav.next_version("1.4.7", "major"), "2.0.0")
        self.assertEqual(bav.next_version("1.4.7", "minor"), "1.5.0")
        self.assertEqual(bav.next_version("1.4.7", "patch"), "1.4.8")

    def test_rejects_malformed_versions(self):
        for bad in ("0.02.0", "01.2.0", "1.2", "v1.2.3", "1.2.3-beta", " 1.2.3", "1.2.3\n", "١.2.3"):
            with self.subTest(bad=bad), self.assertRaises(bav.BumpError):
                bav.next_version(bad, "patch")


class AppVersionBumpTest(unittest.TestCase):
    """Run the script against a disposable copy of the five version files."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "repo"
        for rel in VERSION_FILES:
            dst = self.root / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / rel, dst)
        self.old = current_version()

    def run_script(self, *args: str, script: Path = SCRIPT) -> subprocess.CompletedProcess:
        return subprocess.run(
            [sys.executable, str(script), "--root", str(self.root), *args],
            capture_output=True, text=True, check=False,
        )

    def versions(self) -> list:
        values = []
        for rel in ("Cargo.toml", "src-tauri/Cargo.toml"):
            text = (self.root / rel).read_text(encoding="utf-8")
            values.append(re.search(r'(?m)^version = "([^"]*)"', text).group(1))
        values.append(json.loads((self.root / CONFIG_REL).read_text(encoding="utf-8"))["version"])
        yml = (self.root / YML_REL).read_text(encoding="utf-8")
        values.append(re.search(r"CFBundleShortVersionString: (\S+)", yml).group(1))
        with (self.root / PLIST_REL).open("rb") as stream:
            values.append(plistlib.load(stream)["CFBundleShortVersionString"])
        return values

    def test_patch_updates_all_five_files(self):
        result = self.run_script("--part", "patch")

        self.assertEqual(result.returncode, 0, result.stderr)
        expected = bav.next_version(self.old, "patch")
        self.assertEqual(self.versions(), [expected] * 5)
        self.assertIn(f"app version: {self.old} -> {expected}", result.stdout)
        self.assertEqual(list(self.root.rglob("*.bump-tmp")), [])

    def test_only_the_version_lines_change(self):
        before = {rel: (self.root / rel).read_text(encoding="utf-8") for rel in VERSION_FILES}

        self.assertEqual(self.run_script("--part", "minor").returncode, 0)

        for rel in VERSION_FILES:
            old_lines = before[rel].split("\n")
            new_lines = (self.root / rel).read_text(encoding="utf-8").split("\n")
            changed = [(a, b) for a, b in zip(old_lines, new_lines) if a != b]
            with self.subTest(rel=rel):
                self.assertEqual(len(old_lines), len(new_lines))
                self.assertEqual(len(changed), 1, changed)

    def test_dependency_version_keys_are_untouched(self):
        cargo = self.root / "src-tauri/Cargo.toml"
        deps_before = re.findall(r'(?m)^\w[\w-]* = \{ version = "[^"]*".*$', cargo.read_text(encoding="utf-8"))
        self.assertTrue(deps_before)

        self.assertEqual(self.run_script("--part", "major").returncode, 0)

        deps_after = re.findall(r'(?m)^\w[\w-]* = \{ version = "[^"]*".*$', cargo.read_text(encoding="utf-8"))
        self.assertEqual(deps_before, deps_after)

    def test_out_of_sync_file_blocks_every_write(self):
        yml = self.root / YML_REL
        yml.write_text(yml.read_text(encoding="utf-8").replace(
            f"CFBundleShortVersionString: {self.old}", "CFBundleShortVersionString: 9.9.9"), encoding="utf-8")
        before = digests(self.root)

        result = self.run_script("--part", "patch")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("out of sync", result.stderr)
        self.assertEqual(digests(self.root), before)

    def test_malformed_version_blocks_every_write(self):
        for bad in ("0.02.0", "1.2", "v1.2.3"):
            with self.subTest(bad=bad):
                for rel in VERSION_FILES:
                    shutil.copy(ROOT / rel, self.root / rel)
                config = self.root / CONFIG_REL
                config.write_text(config.read_text(encoding="utf-8").replace(
                    f'"version": "{self.old}"', f'"version": "{bad}"'), encoding="utf-8")
                before = digests(self.root)

                result = self.run_script("--part", "patch")

                self.assertNotEqual(result.returncode, 0)
                self.assertIn("X.Y.Z", result.stderr)
                self.assertEqual(digests(self.root), before)

    def test_duplicate_entry_blocks_every_write(self):
        yml = self.root / YML_REL
        yml.write_text(yml.read_text(encoding="utf-8")
                       + f"\n        CFBundleShortVersionString: {self.old}\n", encoding="utf-8")
        before = digests(self.root)

        result = self.run_script("--part", "patch")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("exactly one", result.stderr)
        self.assertEqual(digests(self.root), before)

    def test_rejects_symlinked_target(self):
        outside = self.root / "outside.toml"
        outside.write_text((self.root / "Cargo.toml").read_text(encoding="utf-8"), encoding="utf-8")
        (self.root / "Cargo.toml").unlink()
        (self.root / "Cargo.toml").symlink_to(outside)
        outside_before = outside.read_bytes()

        result = self.run_script("--part", "patch")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("symlink", result.stderr)
        self.assertEqual(outside.read_bytes(), outside_before)
        self.assertEqual(self.versions()[2:], [self.old] * 3)

    def test_dry_run_writes_nothing(self):
        before = digests(self.root)

        result = self.run_script("--part", "patch", "--dry-run")

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f"{self.old} -> {bav.next_version(self.old, 'patch')}", result.stdout)
        self.assertEqual(digests(self.root), before)
        self.assertFalse((self.root / "target").exists())

    def test_combined_with_build_number_bump(self):
        build_before = json.loads((self.root / CONFIG_REL).read_text(encoding="utf-8"))["bundle"]["iOS"]["bundleVersion"]
        for part in ("patch", "minor"):
            with self.subTest(part=part):
                for rel in VERSION_FILES:
                    shutil.copy(ROOT / rel, self.root / rel)
                self.assertEqual(self.run_script("--part", part).returncode, 0)
                self.assertEqual(self.run_script(script=BUILD_SCRIPT).returncode, 0)

                config = json.loads((self.root / CONFIG_REL).read_text(encoding="utf-8"))
                self.assertEqual(config["version"], bav.next_version(self.old, part))
                self.assertEqual(config["bundle"]["iOS"]["bundleVersion"], str(int(build_before) + 1))
                with (self.root / PLIST_REL).open("rb") as stream:
                    info = plistlib.load(stream)
                self.assertEqual(info["CFBundleShortVersionString"], bav.next_version(self.old, part))
                self.assertEqual(info["CFBundleVersion"], str(int(build_before) + 1))


if __name__ == "__main__":
    unittest.main()
