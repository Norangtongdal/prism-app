"""Source-level pins for the team MVP spec rows fixed on feat/spec-alignment
(Nov 10 기능명세서 · QA 테스트 케이스). Each assertion names the spec row it
guards. Stdlib only, so it runs anywhere; the Rust unit tests cover the pure
logic (pagination gate, toast window, nickname mapping)."""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative):
    return (ROOT / relative).read_text(encoding="utf-8")


class SpecAlignmentTest(unittest.TestCase):
    def test_settings_main_has_the_notices_row_for_the_api_list(self):
        # DEC-261124-settings-notices-row-b3e9: the notices row is reachable (8-x, decision).
        settings = read("src/screens/settings.rs")
        self.assertIn("go(SettingsView::Notices)", settings)
        self.assertIn('"공지사항"', settings)

    def test_thought_buffer_skip_records_nothing_and_goes_to_comments(self):
        # Spec 4-9 1/3 · QA D-05: 건너뛰기 leaves the buffer and opens the comment input.
        buffer = read("src/screens/thought_buffer.rs")
        # The v2 sheet (ff3e69e, DEC-261124-thought-v2-edit-7d1b) replaced the
        # named helper with a local skip callback that still records nothing.
        self.assertIn("let skip = Callback::new(move |()| {", buffer)
        self.assertIn("flow.step1.set(None);", buffer)
        self.assertIn("screen.set(Screen::Comments);", buffer)

    def test_closing_a_thought_with_an_answer_asks_before_discarding(self):
        # Spec 4-8 / 9-3 · QA D-08: X or dim with an answer shows the leave prompt.
        buffer = read("src/screens/thought_buffer.rs")
        self.assertIn("request_close.run(())", buffer)
        self.assertIn('id="thought-leave"', buffer)
        self.assertIn('confirm_label="그만두기"', buffer)
        self.assertIn('cancel_label="계속 쓰기"', buffer)

    def test_composer_error_sits_above_the_input_bar_with_retry(self):
        # Spec 5-14 · QA E-10: the failure banner is above the input row.
        composer = read("src/components/comments_interactions.rs")
        self.assertLess(composer.index('id="composer-error"'), composer.index('class="composer-row"'))
        self.assertLess(composer.index('class="composer-retry"'), composer.index('class="composer-row"'))

    def test_draft_banner_has_a_close_control(self):
        # Spec 4-10: the draft notice banner carries a 닫기 control.
        composer = read("src/components/comments_interactions.rs")
        self.assertIn('class="composer-draft-dismiss"', composer)

    def test_toasts_dismiss_themselves_through_the_shared_timer(self):
        # Spec 9-4 · QA G-06: every toast surface clears after 2–3 seconds.
        toast = read("src/components/toast.rs")
        self.assertIn("TOAST_VISIBLE_MS: i32 = 2_500", toast)
        self.assertIn("pub fn auto_clear_message", toast)
        for path in (
            "src/screens/settings.rs",
            "src/screens/activity_comments.rs",
            "src/screens/activity_thoughts.rs",
        ):
            with self.subTest(file=path):
                self.assertIn("auto_clear_message(", read(path))

    def test_scroll_sentinel_is_gated_on_a_failed_page(self):
        # Spec 2-11 · QA B-09: a failed load-more keeps 다시 시도 and never auto-advances.
        home = read("src/screens/home_feed.rs")
        self.assertIn("may_auto_load(can_load_more, !error.is_empty())", home)
        self.assertIn('"다시 시도"', home)

    def test_cluster_sheet_names_the_cluster_and_keeps_close_and_correction(self):
        # Spec 6-3 · QA F-07/F-08: name + × close; 분류 수정 요청 kept (decision).
        detail = read("src/screens/opinion_map_detail.rs")
        self.assertIn("group.name.clone()", detail)
        self.assertIn('aria-label="닫기"', detail)
        self.assertIn("분류 수정 요청", detail)

    def test_nickname_taken_is_mapped_and_blocks_the_rejected_name(self):
        # Spec 1-3 / 8-6 · QA A-09 / K-08: 409 nickname_taken is one shared message.
        api = read("src/api.rs")
        self.assertIn('Some("nickname_taken") => NICKNAME_TAKEN_MESSAGE', api)
        nickname = read("src/screens/nickname.rs")
        self.assertIn("core::nickname_rejected(", nickname)
        sheet = read("src/screens/settings_nickname.rs")
        self.assertIn("nickname_candidate(&state.nickname_input.get()).is_none()", sheet)
        self.assertIn("nickname_sheet.set(false);", read("src/screens/settings_nickname.rs"))


if __name__ == "__main__":
    unittest.main()
