"""Check exported design assets and bundled iOS icons without external dependencies."""

import json
import re
import struct
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
BRAND = ROOT / "public/brand"
APP_ICONS = ROOT / "src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset"


def png_dimensions(path):
    with path.open("rb") as image:
        header = image.read(24)
    if len(header) != 24 or header[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR":
        raise ValueError(f"Invalid PNG header: {path}")
    return struct.unpack(">II", header[16:24])


def validate_svg(svg):
    root = ET.fromstring(svg)
    if root.tag != "{http://www.w3.org/2000/svg}svg":
        raise ValueError("Unexpected SVG root")
    for node in root.iter():
        if node.tag.rsplit("}", 1)[-1].lower() in {"script", "foreignobject", "image"}:
            raise ValueError("Active or embedded SVG content")
        for key, value in node.attrib.items():
            name = key.rsplit("}", 1)[-1].lower()
            if name.startswith("on") or name == "href" or "url(" in value.lower():
                raise ValueError("Active or linked SVG content")


class BrandAssetsTest(unittest.TestCase):
    def test_start_logo_url_matches_trunk_copy_dir_output(self):
        start = (ROOT / "src/screens/start.rs").read_text(encoding="utf-8")
        html = (ROOT / "index.html").read_text(encoding="utf-8")
        match = re.search(r'<img src="([^"]+)" alt="Prism"', start)
        self.assertIsNotNone(match)
        self.assertIn('href="public"', html)
        image_url = match.group(1).removeprefix("/")
        self.assertEqual(image_url, "public/brand/prism-lockup.png")
        self.assertTrue((ROOT / image_url).is_file())
        self.assertFalse((ROOT / "brand/prism-lockup.png").exists())

    def test_exported_assets_are_present_and_safe(self):
        icons = sorted((BRAND / "icons").glob("*.svg"))
        self.assertEqual(len(icons), 74)
        self.assertEqual(sum("filled" in p.stem for p in icons), 6)
        for icon in icons:
            with self.subTest(icon=icon.name):
                validate_svg(icon.read_text(encoding="utf-8"))
        # 5211ba1 added the four goggles onboarding frames (11 -> 15).
        self.assertEqual(len(list(BRAND.glob("character-*.png"))), 15)
        for name in ("prism-symbol", "prism-wordmark", "prism-lockup", "spinner"):
            self.assertTrue((BRAND / f"{name}.png").is_file())

    def test_app_image_references_exist(self):
        sources = set()
        for component in (ROOT / "src").rglob("*.rs"):
            source_text = component.read_text(encoding="utf-8")
            sources.update(re.findall(r'\bsrc="(/?(?:public/)?brand/[^"{}]+)"', source_text))
            sources.update(re.findall(r'const \w+: &str = "(public/brand/[^"{}/]+\.(?:png|svg))"', source_text))
        self.assertGreater(len(sources), 3)
        for source in sorted(sources):
            with self.subTest(source=source):
                relative = source.removeprefix("/")
                if relative.startswith("brand/"):
                    relative = "public/" + relative
                self.assertTrue((ROOT / relative).is_file())

    def test_ios_icon_slots_match_declared_sizes(self):
        slots = json.loads((APP_ICONS / "Contents.json").read_text())['images']
        self.assertEqual(len(slots), 18)
        for slot in slots:
            pixels = round(float(slot['size'].split('x')[0]) * float(slot['scale'][:-1]))
            with self.subTest(slot=slot['filename']):
                self.assertEqual(png_dimensions(APP_ICONS / slot['filename']), (pixels, pixels))

    def test_validation_rejects_active_svg_and_invalid_png(self):
        with self.assertRaises(ValueError):
            validate_svg('<svg xmlns="http://www.w3.org/2000/svg"><script/></svg>')
        with self.assertRaises(ValueError):
            png_dimensions(ROOT / "README.md")


if __name__ == "__main__":
    unittest.main()
