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

    def test_shared_nav_keeps_the_mvp_three_item_composition(self):
        nav = read("src/components/bottom_nav.rs")
        # DEC-261124 bottom-nav decision (2026-11-24, user decision): 피드 ·
        # 내 활동 · 설정; 내 활동 opens 저장한 이슈.
        for label in ("홈", "내 활동", "설정"):
            with self.subTest(label=label):
                self.assertIn(label, nav)
        for removed in ("검색",):
            with self.subTest(removed=removed):
                self.assertNotIn(removed, nav)
        self.assertIn("Screen::Saved", nav)
        # The account gate is gone: no MVP destination needs a login.
        self.assertNotIn("require_account", nav)
        self.assertIn("Screen::Settings", nav)

    def test_legacy_tab_bar_styles_are_gone(self):
        styles = read("styles.css")
        self.assertNotIn(".tab-bar", styles)

    def test_nav_hidden_on_pre_auth_screens_exactly(self):
        app = read("src/app.rs")
        # The nav renders for every in-app screen and never for the pre-auth
        # journey.  MVP journey: Splash/Onboarding/Nickname/Terms — Home is
        # in-app, so it must NOT be part of that list.
        self.assertIn(
            "!matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) "
            "| Screen::Nickname | Screen::Terms)",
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
        # Spec 4-1 (feat/spec-alignment): the tabs read one shared issue feed.
        self.assertIn("issue_id_for_article(&items, article_id)", comments)
        self.assertIn("issue_id_for_article(&items, header_article_id)", opinion_map)
        self.assertIn("issues_for_article(shared, article_id", comments)
        self.assertIn("issues_for_article(shared, header_article_id", opinion_map)
        self.assertIn("spawn_issue_save(", issue_tabs)
        self.assertIn("saved=home_state.saved", app)
        self.assertIn("state.is_pending(id)", issue_tabs)
        self.assertIn("state.is_saved(id)", issue_tabs)
        # MVP D2: the 로그인 필요 popup wiring is removed from every reachable
        # path, so the shell no longer routes a screen through a login return.
        self.assertNotIn("comments_login_return", app)
        self.assertIn("destination.set(Some(Screen::OpinionMap))", opinion_map)
        self.assertNotIn("Screen::Login", read("src/screens/comments_view_sheets.rs"))
        self.assertNotIn("target.set(Some(Screen::Comments))", read("src/screens/comments_view_sheets.rs"))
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
        self.assertIn("var(--prism-color-brand)", styles)  # O4: the AI accent is the brand token
        self.assertIn("min-height: 40px", styles)

    def test_readme_documents_the_rewrite_display(self):
        doc = read("README.md")
        self.assertIn("AI 재작성 기사", doc)
        self.assertIn("/v1/articles/:id", doc)


class MvpAnonymousIdentityTest(unittest.TestCase):
    """Pin the MVP pivot contracts: 로그인 없음 · 닉네임만 입력, the one-time
    consent marker, and the 닉네임 2–12자 rule mirrored in core and Settings."""

    def test_splash_routes_onboarding_nickname_consent_then_home(self):
        core = read("src/core.rs")
        self.assertIn("pub fn splash_destination(onboarded: bool, has_nickname: bool, consented: bool)", core)
        self.assertIn("Screen::Onboarding(1)", core)
        self.assertIn("Screen::Nickname", core)
        self.assertIn("Screen::Terms", core)
        # No login destination remains in the startup routing.
        self.assertNotIn("pub fn require_account", core)

    def test_onboarding_hands_off_to_nickname_not_start(self):
        onboarding = read("src/screens/onboarding.rs")
        self.assertIn("pub const AFTER_ONBOARDING: Screen = Screen::Nickname;", onboarding)
        self.assertIn("ONBOARDED_KEY: &str = \"prism-onboarded\"", onboarding)

    def test_consent_screen_drops_marketing_and_adds_public_comment_consent(self):
        data = read("src/screens/account_data.rs")
        terms = read("src/screens/terms.rs")
        self.assertNotIn("마케팅", data)
        self.assertIn("댓글 공개·AI 분석", data)
        # The consent marker is device-local and has no server record.
        self.assertIn("session::store_consent()", terms)
        self.assertIn("CONSENT_KEY: &str = \"prism-consented\"", read("src/session.rs"))

    def test_nickname_is_two_through_twelve_code_points_in_app_and_settings(self):
        core = read("src/core.rs")
        logic = read("src/screens/settings_logic.rs")
        self.assertIn("pub fn valid_nickname", core)
        self.assertIn("(2..=12).contains(&trimmed.chars().count())", core)
        self.assertIn("pub const NICKNAME_MIN: usize = 2;", logic)
        self.assertIn("pub const NICKNAME_MAX: usize = 12;", logic)

    def test_device_identity_uses_the_keychain_and_the_anonymous_route(self):
        session = read("src/session.rs")
        api = read("src/api.rs")
        native = read("src-tauri/src/lib.rs")
        self.assertIn("pub async fn load_device_id()", session)
        self.assertIn("pub async fn store_device_id(", session)
        self.assertIn("\"device_id_load\"", session)
        self.assertIn("fn device_id_store(device_id: String)", native)
        self.assertIn("fn device_id_load()", native)
        self.assertIn("\"/v1/auth/anonymous\"", api)
        # The existing Bearer contract stays the only write authorization.
        self.assertIn("Bearer {token}", api)

    def test_ai_comment_draft_failure_keeps_the_composer_usable(self):
        api = read("src/api.rs")
        app = read("src/app.rs")
        buffer = read("src/screens/thought_buffer.rs")
        comments = read("src/screens/comments.rs")
        # DEC-261124-thought-v2-edit-7d1b (ff3e69e) replaced the standalone AI
        # comment-draft request with the thought sheet's "이 정리로 댓글 초안
        # 쓰기" hand-off, so the composer no longer calls that endpoint.
        self.assertNotIn('"/v1/ai/comment-draft"', api + app + buffer + comments)

        # D-10 and D-12 verify the visible draft, no automatic post, and the
        # fallback on AI failure. This guard checks the wiring across remounts.
        start = "let hand_off = Callback::new(move |()| {"
        self.assertIn(start, buffer)
        hand_off = buffer.split(start, 1)[1].split("\n  });", 1)[0]
        self.assertIn("comment_draft.set(Some(super::comments_state::framed_draft(random_frame_index(), &draft)));", hand_off)
        self.assertIn("screen.set(Screen::Comments);", hand_off)
        self.assertNotIn("api::", hand_off)
        self.assertIn("comment_draft=pending_comment_draft", app)
        self.assertIn("if let Some(draft) = pending_comment_draft.get()", app)
        self.assertIn("comments_composer.set(draft);", app)
        self.assertIn("pending_comment_draft.set(None);", app)
        self.assertIn("composer_draft=comments_composer", app)
        self.assertIn("let composer_text = composer_draft.unwrap_or(composer_text);", comments)


class MvpHiddenEntryPointTest(unittest.TestCase):
    """D2 hides 빼기 entry points with the `hidden` attribute instead of deleting
    them. Author `display` rules outrank the UA `[hidden]` default, so the base
    stylesheet must force it — otherwise every hidden control stays visible."""

    def test_base_stylesheet_forces_the_hidden_attribute(self):
        styles = read("styles.css")
        self.assertIn("[hidden] { display: none !important; }", styles)
        # The global button rule is why the override is required: it sets
        # `display: inline-flex` on every button, including hidden ones.
        self.assertIn("button { display: inline-flex;", styles)

    def test_stylesheet_loads_first_so_the_override_is_the_base(self):
        html = read("index.html")
        self.assertLess(html.index('href="styles.css"'), html.index('href="components.css"'))

    def test_hidden_entry_points_keep_the_attribute(self):
        pins = {
            "src/screens/home.rs": ('class="home-bell" hidden=true', 'class="home-new-issues-pill" hidden=true'),
            "src/screens/issue_tabs.rs": ('class="detail-topbar-button save-toggle" hidden=true',),
            "src/screens/briefing.rs": ('class="detail-topbar-button save-toggle" hidden=true',),
            # Sort stays hidden (빼기); tone filter, reply, thread, common
            # intersection and private save were re-exposed by MVP tier 2-4.
            "src/screens/comments_controls.rs": ('class="comments-sort-bar" hidden=true',),
            "src/components/feedback.rs": ('class="reaction-chip" hidden=true',),
        }
        for path, fragments in pins.items():
            text = read(path)
            for fragment in fragments:
                with self.subTest(path=path, fragment=fragment):
                    self.assertIn(fragment, text)

    def test_no_dynamic_or_false_hidden_attribute_exists(self):
        # A dynamic `hidden` (or `hidden="false"`) would rely on the attribute
        # being removed; every current use is a static, intentional hide.
        for path in (ROOT / "src").rglob("*.rs"):
            text = path.read_text(encoding="utf-8")
            for banned in ("hidden=move", "hidden=false", 'hidden="false"'):
                with self.subTest(path=path.name, banned=banned):
                    self.assertNotIn(banned, text)


class CommentComposerOrderTest(unittest.TestCase):
    """Regression (TestFlight 0.2.11): wrapped composers must take the pinned order, or they render above the header."""

    def test_every_composer_wrapper_is_pinned_below_the_list(self):
        css = read("comments.css")
        view = read("src/screens/comments_view.rs")
        wrappers = ["comments-main-composer", "reply-composer-wrapper"]
        for name in wrappers:
            with self.subTest(wrapper=name):
                # The wrapper must be rendered by the live Comments view ...
                self.assertIn(name, view)
                # ... and must receive the same order as the composer itself.
                self.assertRegex(css, r"\.comments-section > \.%s" % re.escape(name))
        order_rule = re.search(r"\.comments-section > \.comment-composer,(.*?)\{ order: 5; \}", css, re.S)
        self.assertIsNotNone(order_rule, "order: 5 rule for the composer is missing")
        for name in wrappers:
            with self.subTest(rule=name):
                self.assertIn(name, order_rule.group(1))


    def test_composer_wrappers_are_sticky_at_the_bottom(self):
        # User requirement: the 댓글 input bar stays pinned at the bottom above the safe area.
        css = read("comments.css")
        blocks = [
            m.group(1)
            for m in re.finditer(
                r"\.comments-section > \.comments-main-composer,\s*\.comments-section > \.reply-composer-wrapper\s*\{([^}]*)\}",
                css,
            )
        ]
        sticky = [body for body in blocks if "position: sticky" in body]
        self.assertTrue(sticky, "the shared sticky rule for both composer wrappers is missing")
        self.assertRegex(sticky[0], r"bottom:\s*calc\(var\(--comments-keyboard-inset, 0px\) \+ max\(34px, env\(safe-area-inset-bottom\)\)\)")
        # The inner form must not also be sticky: a sticky child cannot leave its wrapper.
        inner = re.search(r"\.comment-composer \{([^}]*)\}", css)
        self.assertIsNotNone(inner)
        self.assertNotIn("position: sticky", inner.group(1))


    def test_keyboard_inset_is_tracked_and_cleaned_up_on_the_comments_screen(self):
        # DEC-261119-sticky-entry-9c3d: the input bar rises above the iOS keyboard via visualViewport.
        module = read("src/screens/comments_keyboard.rs")
        self.assertIn("visual_viewport()", module)
        self.assertIn('add_event_listener_with_callback("resize"', module)
        self.assertIn("remove_event_listener_with_callback", module)
        self.assertIn("on_cleanup", module)
        self.assertIn("--comments-keyboard-inset", module)
        self.assertIn("track_keyboard_inset()", read("src/screens/comments.rs"))
        self.assertIn("var(--comments-keyboard-inset, 0px)", read("comments.css"))


class ArticleImageCspTest(unittest.TestCase):
    """DEC-261119-article-image-change-note-6a4e: only the observed Daum image hosts may load photos."""

    def test_img_src_allows_only_the_observed_daum_image_hosts_in_prod_and_dev(self):
        import json
        conf = json.loads(read("src-tauri/tauri.conf.json"))
        csp = conf["app"]["security"]
        for key in ("csp", "devCsp"):
            with self.subTest(policy=key):
                directive = [d.strip() for d in csp[key].split(";") if d.strip().startswith("img-src")][0]
                self.assertEqual(
                    directive,
                    "img-src 'self' data: https://img1.daumcdn.net https://t1.daumcdn.net",
                )
                self.assertNotIn("*", directive)


class Figma8010MicroGeometryTest(unittest.TestCase):
    """Figma 8010:5497 bubble geometry and 8010:182 LoadMore row, pinned to the measured node data."""

    def test_bubble_sizes_and_slots_match_the_measured_frame(self):
        source = read("src/screens/opinion_map.rs")
        self.assertIn("(8, 72.0), (13, 92.0), (21, 112.0), (25, 126.0), (33, 150.0)", source)
        self.assertIn("(85.0, 90.0), (275.0, 95.0), (80.0, 270.0), (280.0, 265.0), (180.0, 330.0)", source)
        self.assertIn("ISSUE_CENTER: (f32, f32) = (178.0, 195.0)", source)

    def test_load_more_row_is_padding_plus_spinner_high(self):
        css = read("home.css")
        self.assertRegex(css, r"\.home-load-more \{[^}]*min-height: 20px")



if __name__ == "__main__":
    unittest.main()
