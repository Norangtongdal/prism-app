"""Pin the project handoff's branch-safety and implementation contracts."""

import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
HANDOFF = ROOT / ".agents/HANDOFF.md"


def workflow_errors(text):
    """Report missing safety instructions and obsolete issue commands."""
    required = {
        "current checkout": r"work on a branch in the \*\*current checkout\*\*",
        "issue entry": r"`/work-issue N` creates or switches",
        "dirty checkout": r"do not switch branches over uncommitted changes",
        "existing branch": r"already on the issue branch, continue in place",
        "branch cleanup": r"branch cleanup, not worktree cleanup",
    }
    errors = [label for label, pattern in required.items() if not re.search(pattern, text, re.I)]
    for old_command in ("/wt-issue", "/wt-list", "/wt-clean"):
        if old_command in text:
            errors.append(f"obsolete command: {old_command}")
    return errors


class HandoffTest(unittest.TestCase):
    def test_current_handoff_keeps_branch_safety(self):
        text = HANDOFF.read_text(encoding="utf-8")
        self.assertEqual(workflow_errors(text), [])
        self.assertIn("This handoff does not supersede the global policy", text)

    def test_missing_safety_rule_and_legacy_command_are_rejected(self):
        text = HANDOFF.read_text(encoding="utf-8")
        unsafe = text.replace("do not switch branches over uncommitted changes", "switch freely")
        self.assertIn("dirty checkout", workflow_errors(unsafe))
        self.assertIn("obsolete command: /wt-issue", workflow_errors(text + "\n/wt-issue"))

    def test_handoff_describes_existing_screens_and_qualified_checks(self):
        text = HANDOFF.read_text(encoding="utf-8")
        for name in ("onboarding", "home", "explore", "briefing", "account", "saved", "states"):
            with self.subTest(screen=name):
                self.assertTrue((ROOT / f"src/screens/{name}.rs").is_file())
                self.assertIn(name, text)
        self.assertIn("../prism-api", text)
        self.assertIn("not proof that a container ran", text)
        self.assertIn("not** pixel accuracy", text)


if __name__ == "__main__":
    unittest.main()
