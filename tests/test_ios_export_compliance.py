"""Pin the iOS export-compliance declaration and build-number scheme.

Pins two release invariants for App Store builds:

- ``ITSAppUsesNonExemptEncryption`` stays ``false`` in the generated plist
  and its xcodegen source (``project.yml``).
- ``CFBundleVersion`` is a standalone decimal build number (source of truth:
  ``bundle.iOS.bundleVersion`` in ``tauri.conf.json``), kept in sync with the
  generated files and distinct from ``CFBundleShortVersionString``.
"""

import json
import plistlib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLIST = ROOT / "src-tauri/gen/apple/prism_iOS/Info.plist"
PROJECT = ROOT / "src-tauri/gen/apple/project.yml"
CONFIG = ROOT / "src-tauri/tauri.conf.json"
KEY = "ITSAppUsesNonExemptEncryption"


def ios_info_properties(text):
    """Extract the ``info.properties`` mapping for the ``prism_iOS`` target.

    Uses only the standard library so the test does not depend on PyYAML. The
    project file is small and indentation-stable, so an indentation-aware scan
    is sufficient and keeps the structural nesting (target -> info -> properties)
    explicit.
    """
    lines = text.splitlines()
    target_start = None
    for idx, line in enumerate(lines):
        if line.strip() == "prism_iOS:" and len(line) - len(line.lstrip()) == 2:
            target_start = idx
            break
    assert target_start is not None, "prism_iOS target not found"

    info_start = None
    for idx in range(target_start + 1, len(lines)):
        line = lines[idx]
        if not line.strip():
            continue
        indent = len(line) - len(line.lstrip())
        if indent <= 2:
            break
        if line.strip() == "info:" and indent == 4:
            info_start = idx
            break
    assert info_start is not None, "info block not found for prism_iOS"

    props_start = None
    for idx in range(info_start + 1, len(lines)):
        line = lines[idx]
        if not line.strip():
            continue
        indent = len(line) - len(line.lstrip())
        if indent <= 4:
            break
        if line.strip() == "properties:" and indent == 6:
            props_start = idx
            break
    assert props_start is not None, "properties block not found for prism_iOS"

    properties = {}
    for idx in range(props_start + 1, len(lines)):
        line = lines[idx]
        if not line.strip():
            continue
        indent = len(line) - len(line.lstrip())
        if indent <= 6:
            break
        if ":" in line.strip():
            key, _, value = line.strip().partition(":")
            properties[key.strip()] = value.strip()
    return properties


class IOSExportComplianceTest(unittest.TestCase):
    def test_info_plist_declares_no_non_exempt_encryption(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        self.assertIn(KEY, info)
        self.assertIs(type(info[KEY]), bool)
        self.assertFalse(info[KEY])

    def test_project_yml_declares_no_non_exempt_encryption(self):
        properties = ios_info_properties(PROJECT.read_text(encoding="utf-8"))
        self.assertIn(KEY, properties)
        # YAML interprets the bare scalar ``false`` as a boolean; keep the source
        # textual form checked here (no YAML parser dependency).
        self.assertEqual(properties[KEY], "false")

    def test_plist_and_project_yml_agree(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        properties = ios_info_properties(PROJECT.read_text(encoding="utf-8"))
        plist_value = "true" if info[KEY] else "false"
        self.assertEqual(plist_value, properties[KEY])

    def test_plist_is_well_formed_xml(self):
        with PLIST.open("rb") as stream:
            plistlib.load(stream)

    def test_info_plist_bundle_version_is_a_decimal_integer(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        self.assertRegex(info["CFBundleVersion"], r"^\d+$")

    def test_build_number_differs_from_marketing_version(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        # The build number must be managed independently of the marketing
        # version, never derived from it.
        self.assertNotEqual(
            info["CFBundleVersion"], info["CFBundleShortVersionString"]
        )
        config = json.loads(CONFIG.read_text(encoding="utf-8"))
        self.assertEqual(info["CFBundleShortVersionString"], config["version"])

    def test_project_yml_bundle_version_agrees_with_plist(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        properties = ios_info_properties(PROJECT.read_text(encoding="utf-8"))
        # The textual YAML scalar keeps its double quotes (see the false test).
        self.assertEqual(properties["CFBundleVersion"].strip('"'), info["CFBundleVersion"])
        self.assertEqual(
            properties["CFBundleShortVersionString"].strip('"'),
            info["CFBundleShortVersionString"],
        )

    def test_config_is_the_build_number_source_of_truth(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        config = json.loads(CONFIG.read_text(encoding="utf-8"))
        self.assertEqual(config["bundle"]["iOS"]["bundleVersion"], info["CFBundleVersion"])


if __name__ == "__main__":
    unittest.main()
