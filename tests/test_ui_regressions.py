"""Pin the 0.1.6 UI regressions: unified Figma bottom nav, consistent character
sizes, and the iOS pinch-zoom lock.  Stdlib only so it runs anywhere."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative):
    return (ROOT / relative).read_text(encoding="utf-8")


class BottomNavTest(unittest.TestCase):
    def test_app_uses_the_shared_figma_bottom_nav(self):
        app = read("src/app.rs")
        home = read("src/screens/home.rs")
        # The floating pill is the only nav for every in-app screen.
        self.assertIn("components::bottom_nav::BottomNav", app)
        self.assertNotIn("class=\"tab-bar\"", app)
        self.assertNotIn("HomeBottomNav", home)

    def test_shared_nav_keeps_the_figma_composition(self):
        nav = read("src/components/bottom_nav.rs")
        for label in ("피드", "검색", "내 활동", "설정"):
            with self.subTest(label=label):
                self.assertIn(label, nav)
        # Saved and Thoughts remain reachable via 내 활동 (require_account).
        self.assertIn("require_account", nav)
        self.assertIn("Screen::Saved", nav)

    def test_legacy_tab_bar_styles_are_gone(self):
        styles = read("styles.css")
        self.assertNotIn(".tab-bar", styles)


class CharacterSizeTest(unittest.TestCase):
    def test_home_greeting_keeps_the_figma_89px_instance(self):
        home_css = read("home.css")
        greeting = re.search(r"\.home-character\s*\{([^}]*)\}", home_css)
        self.assertIsNotNone(greeting, ".home-character rule missing")
        self.assertIn("width: 89px", greeting.group(1))
        self.assertIn("height: 89px", greeting.group(1))

    def test_empty_state_characters_use_the_figma_110x130_instance(self):
        home_css = read("home.css")
        empty = re.search(r"\.home-empty-character\s*\{([^}]*)\}", home_css)
        self.assertIsNotNone(empty, ".home-empty-character rule missing")
        self.assertIn("width: 110px", empty.group(1))
        self.assertIn("height: 130px", empty.group(1))

        styles = read("styles.css")
        for rule in re.findall(r"\.(empty-character|state-character)\s*\{([^}]*)\}", styles):
            self.assertIn("width: 110px", rule[1], rule)
            self.assertIn("height: 130px", rule[1], rule)
            self.assertIn("object-fit: contain", rule[1], rule)
            self.assertNotIn("120px", rule[1], rule)

    def test_comment_empty_image_is_sized(self):
        comments = read("src/components/comments_states.rs")
        self.assertIn('class="empty-character"', comments)


class ZoomLockTest(unittest.TestCase):
    def test_viewport_policy_blocks_pinch_zoom(self):
        html = read("index.html")
        viewport = re.search(r'<meta name="viewport" content="([^"]+)"', html)
        self.assertIsNotNone(viewport, "viewport meta missing")
        content = viewport.group(1)
        self.assertIn("user-scalable=no", content)
        self.assertIn("maximum-scale=1", content)
        # Responsive layout is preserved (user decision: 반응형은 ok).
        self.assertIn("width=device-width", content)
        self.assertIn("viewport-fit=cover", content)

    def test_css_guards_double_tap_zoom(self):
        styles = read("styles.css")
        self.assertIn("touch-action: manipulation", styles)
        self.assertIn("-webkit-text-size-adjust: 100%", styles)


if __name__ == "__main__":
    unittest.main()