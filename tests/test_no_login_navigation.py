"""D2 pin: the comment screen never opens the login prompt or navigates to the hidden login screen.

A missing session is re-established with the device anonymous login instead.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMMENT_SCREEN_FILES = [
    "src/screens/comments.rs",
    "src/screens/comments_view.rs",
    "src/screens/comments_view_sheets.rs",
    "src/screens/comments_state.rs",
]
FORBIDDEN = ["Screen::Login", "login_prompt.set(true)"]
# Reachable surfaces (D2): none may open the login prompt.
REACHABLE_FILES = [
    "src/screens/home_feed.rs",
    "src/screens/briefing.rs",
    "src/screens/opinion_map.rs",
    "src/screens/settings.rs",
    "src/screens/thought_buffer.rs",
]


class NoLoginNavigationTest(unittest.TestCase):
    def test_comment_screen_never_navigates_to_login_or_prompts(self):
        for relative in COMMENT_SCREEN_FILES:
            source = (ROOT / relative).read_text(encoding="utf-8")
            for needle in FORBIDDEN:
                with self.subTest(file=relative, needle=needle):
                    self.assertNotIn(needle, source)

    def test_reachable_surfaces_never_open_the_login_prompt(self):
        for relative in REACHABLE_FILES:
            source = (ROOT / relative).read_text(encoding="utf-8")
            with self.subTest(file=relative):
                self.assertNotIn("login_prompt.set(true)", source)


if __name__ == "__main__":
    unittest.main()
