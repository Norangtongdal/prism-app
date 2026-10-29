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

    def test_nav_hidden_on_pre_auth_screens_exactly(self):
        app = read("src/app.rs")
        # The nav must be rendered for every in-app screen, and never for the
        # pre-auth journey.  The exclusion list is a single literal match:
        # Splash/Onboarding/Start/Login/Register/Terms/Interests — Home is
        # in-app, so it must NOT be part of that list.
        self.assertIn(
            "!matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) "
            "| Screen::Start | Screen::Login | Screen::Register | Screen::Terms "
            "| Screen::Interests)",
            app,
        )
        # The nav guard must exist, so the negative assertion below is meaningful.
        self.assertIn("components::bottom_nav::BottomNav", app)
        self.assertIn("request_navigation", app)

    def test_settings_item_keeps_accessible_coming_soon_notice(self):
        nav = read("src/components/bottom_nav.rs")
        # The button stays functionally disabled (aria-disabled, no navigation)
        # but must announce 준비 중 accessibly and show a visible status notice.
        self.assertIn('aria-disabled="true"', nav)
        self.assertIn('aria-label="설정 준비 중"', nav)
        self.assertIn('role="status"', nav)
        self.assertIn("설정은 준비 중입니다", nav)
        self.assertIn("set_timeout", nav)
        home_css = read("home.css")
        self.assertIn(".home-nav-notice", home_css)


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

    def test_README_scopes_pinch_lock_to_ios(self):
        doc = read("README.md")
        self.assertIn("iOS", doc)
        # The pinch lock is an iOS-only concern; the README must not claim a
        # cross-platform guarantee.
        text = doc[doc.find("Pinch zoom"):doc.find("Pinch zoom") + 260] if "Pinch zoom" in doc else ""
        if text:
            self.assertIn("iOS", text)
            self.assertIn("accessibility zoom", text)


if __name__ == "__main__":
    unittest.main()
