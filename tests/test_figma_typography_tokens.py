"""Pin the Figma-confirmed briefing typography and surface values so the
shipped app cannot drift from the design source again.

Every pinned value was read from the final Figma file
(Prism 디자인_전달용 (최종본), key tTZI0OhLwdCGmbT7RSi0Si):
- Foundations 10:268 text scale uses only Regular 400 / Medium 500 / Bold 700;
  no Semi Bold (600) exists anywhere in the scale.
- Controls 8:9 Button labels are Button/16-Medium (500); Input fields use
  Body/15-Regular.
- Briefing frames 18:1708 / 18:1820 / 35:4491 and the sources sheet 19:1944
  (Sheet/Header 10:260) fix the per-node styles asserted below.

Stdlib only so it runs anywhere."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative):
    return (ROOT / relative).read_text(encoding="utf-8")


def rule(css, selector):
    # Anchor on a rule boundary so "button" does not match the "button" inside
    # a selector list like "input, button { ... }".
    match = re.search(r"(?:^|\})\s*" + re.escape(selector) + r"\s*\{([^}]*)\}", css)
    return match.group(1) if match else None


class TypeScaleTest(unittest.TestCase):
    def test_weight_tokens_only_define_the_figma_scale(self):
        tokens = read("design-system.css")
        weights = re.findall(r"--prism-font-weight-([a-z]+):\s*(\d+)", tokens)
        self.assertEqual(
            sorted(weights),
            [("bold", "700"), ("medium", "500"), ("regular", "400")],
            "Figma Foundations 10:268 defines only 400/500/700",
        )

    def test_no_semi_bold_remains_on_pinned_rules(self):
        styles = read("styles.css")
        for selector in (
            "button",
            ".briefing-tabs .tab, .activity-tab",
            ".state-title",
            ".summary-box h2",
            ".unconfirmed h2",
            ".perspective-card h3",
            ".briefing-sheet h2",
            ".briefing-unavailable h1",
        ):
            block = rule(styles, selector)
            self.assertIsNotNone(block, f"{selector} rule missing")
            self.assertNotIn("font-weight: 600", block, selector)


class ControlTypographyTest(unittest.TestCase):
    def test_base_button_uses_the_figma_medium_label(self):
        block = rule(read("styles.css"), "button")
        self.assertIsNotNone(block)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", block)

    def test_input_uses_the_figma_body_15_field_text(self):
        block = rule(read("styles.css"), "input")
        self.assertIsNotNone(block)
        self.assertIn("font-size: var(--prism-font-body-15)", block)

    def test_issue_tabs_use_the_figma_medium_tab_label(self):
        block = rule(read("styles.css"), ".briefing-tabs .tab, .activity-tab")
        self.assertIsNotNone(block)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", block)

    def test_state_titles_use_the_empty_state_bold_title(self):
        block = rule(read("styles.css"), ".state-title")
        self.assertIsNotNone(block)
        self.assertIn("font-weight: var(--prism-font-weight-bold)", block)
        self.assertIn("line-height: var(--prism-line-title-16)", block)


class BriefingSurfaceTest(unittest.TestCase):
    def setUp(self):
        self.styles = read("styles.css")

    def test_summary_box_matches_frame_18_1737(self):
        box = rule(self.styles, ".summary-box")
        self.assertIn("background: var(--prism-brand-subtle)", box)
        self.assertIn("border-radius: var(--prism-radius-lg)", box)
        head = rule(self.styles, ".summary-box h2")
        self.assertIn("font-size: var(--prism-font-caption-12)", head)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", head)
        self.assertIn("color: var(--prism-color-text-brand)", head)
        body = rule(self.styles, ".summary-box p")
        self.assertIn("font-size: var(--prism-font-body-15)", body)
        self.assertIn("line-height: var(--prism-line-body-15-regular)", body)

    def test_unconfirmed_box_matches_frame_18_1755(self):
        box = rule(self.styles, ".unconfirmed")
        self.assertIsNotNone(box, ".unconfirmed container rule missing")
        self.assertIn("background: var(--prism-color-surface-subtle)", box)
        self.assertIn("border-radius: var(--prism-radius-lg)", box)
        head = rule(self.styles, ".unconfirmed h2")
        self.assertIn("font-weight: var(--prism-font-weight-medium)", head)

    def test_perspectives_toggle_matches_frame_18_1765(self):
        toggle = rule(self.styles, ".perspectives-toggle")
        self.assertIn("font-size: var(--prism-font-title-16)", toggle)
        self.assertIn("font-weight: var(--prism-font-weight-bold)", toggle)
        self.assertIn("background: var(--prism-color-surface-subtle)", toggle)
        self.assertIn("border-radius: var(--prism-radius-lg)", toggle)

    def test_perspective_card_matches_component_17_1643(self):
        card = rule(self.styles, ".perspective-card")
        self.assertIn("border: 1px solid var(--prism-color-border-default)", card)
        self.assertIn("border-radius: var(--prism-radius-lg)", card)
        self.assertIn("padding: 14px 16px", card)
        head = rule(self.styles, ".perspective-card h3")
        self.assertIn("font-size: var(--prism-font-body-15)", head)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", head)
        body = rule(self.styles, ".perspective-card p")
        self.assertIn("font-size: var(--prism-font-body-14)", body)
        self.assertIn("line-height: var(--prism-line-body-14)", body)
        link = rule(self.styles, ".source-link")
        self.assertIn("font-size: var(--prism-font-caption-12)", link)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", link)

    def test_related_card_matches_frame_18_1775(self):
        card = rule(self.styles, ".related-card")
        self.assertIn("border: 1px solid var(--prism-color-border-default)", card)
        self.assertIn("border-radius: var(--prism-radius-lg)", card)
        kind = rule(self.styles, ".related-type")
        self.assertIn("font-size: var(--prism-font-caption-12)", kind)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", kind)
        self.assertIn("color: var(--prism-color-text-brand)", kind)
        title = rule(self.styles, ".related-card strong")
        self.assertIsNotNone(title, ".related-card strong rule missing")
        self.assertIn("font-size: var(--prism-font-body-14)", title)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", title)

    def test_sources_sheet_title_matches_sheet_header_10_260(self):
        head = rule(self.styles, ".briefing-sheet h2")
        self.assertIn("font-weight: var(--prism-font-weight-bold)", head)
        self.assertIn("line-height: var(--prism-line-title-16)", head)

    def test_unavailable_title_matches_empty_state_instance(self):
        head = rule(self.styles, ".briefing-unavailable h1")
        self.assertIn("font-size: var(--prism-font-title-16)", head)
        self.assertIn("font-weight: var(--prism-font-weight-bold)", head)


if __name__ == "__main__":
    unittest.main()
