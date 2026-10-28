"""Pin the iOS export-compliance declaration for App Store builds."""

import plistlib
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
PLIST = ROOT / "src-tauri/gen/apple/prism_iOS/Info.plist"
PROJECT = ROOT / "src-tauri/gen/apple/project.yml"
KEY = "ITSAppUsesNonExemptEncryption"


class IOSExportComplianceTest(unittest.TestCase):
    def test_info_plist_declares_no_non_exempt_encryption(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        self.assertIn(KEY, info)
        self.assertIs(type(info[KEY]), bool)
        self.assertFalse(info[KEY])

    def test_project_yml_declares_no_non_exempt_encryption(self):
        data = yaml.safe_load(PROJECT.read_text(encoding="utf-8"))
        properties = data["targets"]["prism_iOS"]["info"]["properties"]
        self.assertIn(KEY, properties)
        self.assertIs(type(properties[KEY]), bool)
        self.assertFalse(properties[KEY])

    def test_plist_and_project_yml_agree(self):
        with PLIST.open("rb") as stream:
            info = plistlib.load(stream)
        data = yaml.safe_load(PROJECT.read_text(encoding="utf-8"))
        properties = data["targets"]["prism_iOS"]["info"]["properties"]
        self.assertEqual(info[KEY], properties[KEY])

    def test_plist_is_well_formed_xml(self):
        # plistlib.load raises on malformed XML; reaching here means it parses.
        with PLIST.open("rb") as stream:
            plistlib.load(stream)


if __name__ == "__main__":
    unittest.main()
