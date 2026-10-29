"""Pin the Figma-confirmed elevation tokens so sheet shadows cannot silently
drift again.  The briefing sources sheet shipped with a hardcoded 15% shadow
while every other bottom sheet used the shared 6% Figma Sheet token.

Figma provenance (Content 10:135, component page, sole design source):
- Prism/Shadow/Sheet:    0 -4px 24px 0 rgba(0, 0, 0, .06)
- Prism/Shadow/Floating: 0  4px 20px 0 rgba(0, 0, 0, .08)

Stdlib only so it runs anywhere."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative):
    return (ROOT / relative).read_text(encoding="utf-8")


class ShadowTokenTest(unittest.TestCase):
    def test_sheet_token_matches_figma_content_10_135(self):
        tokens = read("design-system.css")
        self.assertIn(
            "--prism-shadow-sheet: 0 -4px 24px 0 rgb(0 0 0 / 6%);",
            tokens,
        )

    def test_floating_token_matches_figma_content_10_135(self):
        tokens = read("design-system.css")
        self.assertIn(
            "--prism-shadow-floating: 0 4px 20px 0 rgb(0 0 0 / 8%);",
            tokens,
        )


class BriefingSheetShadowTest(unittest.TestCase):
    def test_briefing_sheet_uses_the_shared_figma_sheet_token(self):
        styles = read("styles.css")
        sheet = re.search(r"\.briefing-sheet\s*\{([^}]*)\}", styles)
        self.assertIsNotNone(sheet, ".briefing-sheet rule missing")
        self.assertIn("var(--prism-shadow-sheet)", sheet.group(1))
        # The pre-fix drift (Figma 6% vs hardcoded 15%) must not return.
        self.assertNotIn("rgba(0,0,0,0.15)", sheet.group(1))

    def test_bottom_sheets_share_the_figma_sheet_shadow(self):
        # Every bottom sheet renders the Figma Prism/Shadow/Sheet elevation.
        for name in ("home.css", "comments.css", "opinion-map.css"):
            with self.subTest(css=name):
                self.assertIn("var(--prism-shadow-sheet)", read(name))


if __name__ == "__main__":
    unittest.main()
