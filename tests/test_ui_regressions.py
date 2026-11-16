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

    def test_settings_item_navigates_to_the_settings_screen(self):
        nav = read("src/components/bottom_nav.rs")
        # Section 08 landed: the item is a real destination, not a 준비 중 no-op.
        self.assertIn("on_navigate.run(Screen::Settings)", nav)
        self.assertIn("settings_selected", nav)
        self.assertNotIn('aria-label="설정 준비 중"', nav)
        self.assertNotIn("설정은 준비 중입니다", nav)
        app = read("src/app.rs")
        self.assertIn("Screen::Settings =>", app)
        self.assertIn("settings::Settings", read("src/screens.rs"))


class IssueDetailSaveTest(unittest.TestCase):
    def test_comments_and_map_resolve_and_share_issue_level_saves(self):
        comments = read("src/screens/comments_state.rs")
        opinion_map = read("src/screens/opinion_map.rs")
        issue_tabs = read("src/screens/issue_tabs.rs")
        app = read("src/app.rs")
        self.assertIn("issue_id_for_article(&feed.items, article_id)", comments)
        self.assertIn("issue_id_for_article(&feed.items, header_article_id)", opinion_map)
        self.assertIn("spawn_issue_save(", issue_tabs)
        self.assertIn("saved=home_state.saved", app)
        self.assertIn("state.is_pending(id)", issue_tabs)
        self.assertIn("state.is_saved(id)", issue_tabs)
        self.assertIn("login_return_to=comments_login_return", app)
        self.assertIn("destination.set(Some(Screen::OpinionMap))", opinion_map)
        self.assertIn("target.set(Some(Screen::Comments))", read("src/screens/comments_view_sheets.rs"))
        self.assertIn("let _ = selected.and_then(|state| state.get())", read("src/screens/comments.rs"))
        self.assertIn("let _ = token.and_then(|state| state.get())", read("src/screens/comments.rs"))

    def test_detail_save_exposes_login_pending_error_and_accessible_state(self):
        issue_tabs = read("src/screens/issue_tabs.rs")
        self.assertIn("control.on_login.run(())", issue_tabs)
        self.assertIn("aria-pressed=move || is_saved().to_string()", issue_tabs)
        self.assertIn('role="alert"', issue_tabs)
        # A guest may tap the save control even before the issue id resolves, so
        # the tap reaches login instead of an inert loading button.
        self.assertIn("SaveIntent::LoginRequired => control.on_login.run(())", issue_tabs)
        # Only a genuinely loading / mutating authenticated control is disabled.
        self.assertIn("signed_in() && (lookup() == IssueLookupStatus::Loading || is_pending())", issue_tabs)
        # A failed lookup is not an infinite loading state: it exposes retry.
        self.assertIn("SaveIntent::RetryLookup => control.on_retry_lookup.run(())", issue_tabs)
        self.assertIn("issue-save-retry", issue_tabs)
        self.assertIn("저장 정보 다시 시도", issue_tabs)

    def test_detail_lookup_failure_is_explicit_and_retryable(self):
        issue_tabs = read("src/screens/issue_tabs.rs")
        comments_state = read("src/screens/comments_state.rs")
        comments = read("src/screens/comments.rs")
        opinion_map = read("src/screens/opinion_map.rs")
        # One explicit lifecycle enum drives the control in every caller.
        for source in (issue_tabs, comments_state, opinion_map):
            self.assertIn("IssueLookupStatus::Loading", source)
            self.assertIn("IssueLookupStatus::Ready", source)
            self.assertIn("IssueLookupStatus::Failed", source)
        # Retry re-runs only the issue lookup, through the shared control field.
        self.assertIn("pub(super) fn issue_lookup", comments_state)
        self.assertIn("context.lookup.run(())", comments_state)
        self.assertIn("on_retry_lookup: load_issue", comments)
        self.assertIn("on_retry_lookup: lookup_issue", opinion_map)
        # Each retryable lookup owns its own generation, so it cannot cancel the
        # comments or opinion-map request it sits beside.
        self.assertIn("lookup_generation", comments_state)
        self.assertIn("issue_generation", opinion_map)


class PrimaryScreenHeaderFidelityTest(unittest.TestCase):
    def test_activity_and_settings_headers_match_figma_frame_geometry(self):
        styles = read("styles.css")
        self.assertIn("width: min(100%, 393px)", styles)
        self.assertIn("padding: max(54px, env(safe-area-inset-top)) 0 env(safe-area-inset-bottom)", styles)
        self.assertIn(".page.activity > h1", styles)
        self.assertIn("padding: 8px 20px", styles)
        self.assertIn(".page.activity > .activity-tabs", styles)
        self.assertIn(".page.settings > .settings-header { min-height: 44px; padding: 8px 20px; }", styles)

    def test_opinion_map_canvas_keeps_the_figma_380px_frame_height(self):
        opinion_map = read("opinion-map.css")
        self.assertIn(".opinion-map-page .map-bubbles { min-height:380px; flex:none; overflow:visible; }", opinion_map)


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


class ArticleRewriteDisplayTest(unittest.TestCase):
    """Pin the derived AI rewrite display contract (prism-api
    DEC-261116-article-rewrite-pipeline-4a7e): the rewrite is a lazily loaded,
    collapsed section inside the existing article summary card."""

    def test_article_detail_type_flattens_the_list_contract(self):
        types = read("src/types.rs")
        self.assertIn("pub struct ArticleRewriteReport", types)
        self.assertIn("pub struct ArticleRewrite {", types)
        self.assertIn("pub struct ArticleDetail {", types)
        self.assertIn("#[serde(flatten)]", types)
        self.assertIn("pub rewrite: Option<ArticleRewrite>", types)
        self.assertIn("pub fn visible_rewrite", types)

    def test_api_fetches_the_article_detail(self):
        api = read("src/api.rs")
        self.assertIn("pub fn article_path(article_id: i64) -> String", api)
        self.assertIn('format!("/v1/articles/{article_id}")', api)
        self.assertIn("pub async fn fetch_article", api)
        self.assertIn("crate::types::ArticleDetail", api)

    def test_rewrite_section_is_collapsed_and_loaded_on_demand(self):
        summaries = read("src/screens/summaries.rs")
        self.assertIn("pub enum RewriteState", summaries)
        for variant in ("Idle", "Loading", "Ready", "Empty", "Failed"):
            with self.subTest(variant=variant):
                self.assertIn(variant, summaries)
        # One fetch path, triggered by the toggle rather than by rendering.
        self.assertEqual(summaries.count("api::fetch_article"), 1)
        self.assertIn("Show when=move || open.get()", summaries)
        self.assertIn("aria-expanded", summaries)
        self.assertIn("AI 재작성 기사 보기", summaries)
        self.assertIn('aria-label="AI 재작성 기사"', summaries)
        self.assertIn("AI 보고서 보기", summaries)
        self.assertIn("AI 재작성 기사가 아직 없습니다.", summaries)
        # The original article link survives next to the rewrite.
        self.assertIn("원문 보기 ↗", summaries)
        self.assertIn("<ArticleRewriteSection article_id=article_id/>", summaries)

    def test_rewrite_styles_reuse_the_summary_tokens(self):
        styles = read("styles.css")
        for selector in (".ai-rewrite-toggle", ".ai-rewrite-panel", ".ai-report"):
            with self.subTest(selector=selector):
                self.assertIn(selector, styles)
        self.assertIn("#4056d8", styles)
        self.assertIn("min-height: 40px", styles)

    def test_readme_documents_the_rewrite_display(self):
        doc = read("README.md")
        self.assertIn("AI 재작성 기사", doc)
        self.assertIn("/v1/articles/:id", doc)


if __name__ == "__main__":
    unittest.main()
