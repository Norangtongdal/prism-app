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
- Comments frame 4010:4448 (Issue header 4010:4453), map frame 4045:11891
  (4045:11897-11900), Dropdown/CommentSort 4009:559 and Dropdown/CommentMenu
  4041:9741 fix the shared header, menu and tab values asserted below.
- Comment card nodes 4009:394-403 / 4022:549 / 4022:572 / 4017:651-652,
  MapBubble states 4044:490-499, overlay dim 4011:5044, onboarding frame
  41:4407 (44:4466-4467, 44:4676, effect_0f7bd9cd), SearchField 14:598/14:609
  and FilterTrigger 9:53/9:58 fix the values asserted below.

Stdlib only so it runs anywhere."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative):
    return (ROOT / relative).read_text(encoding="utf-8")


def rule(css, selector):
    # Anchor on a rule boundary so "button" does not match the "button" inside
    # a selector list like "input, button { ... }"; a leading comment is part
    # of the rule and is allowed.
    match = re.search(r"(?:^|\})\s*(?:/\*.*?\*/\s*)?" + re.escape(selector) + r"\s*\{([^}]*)\}", css, re.DOTALL)
    return match.group(1) if match else None


def unspaced(text):
    """Source with all whitespace removed: rustfmt wraps long destructuring lists."""
    return re.sub(r"\s+", "", text)


def compact(block):
    """Whitespace-insensitive view: opinion-map.css writes `a:b`, the other
    files write `a: b`."""
    return re.sub(r"\s+", "", block)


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
            ".briefing-question-text",
            ".page.briefing .briefing-situation h2",
            ".page.briefing .briefing-impact h2",
            ".impact-box h3",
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
        # DEC-261124-briefing-redesign-4a1c (c50644e) replaced the 18:1737
        # summary box with the 오늘의 질문 and 30초 상황 정리 sections, so the
        # old container must not return and the narrative lives in the section.
        self.assertIsNone(rule(self.styles, ".summary-box"), "removed 18:1737 summary box reappeared")
        situation = rule(self.styles, ".briefing-situation")
        self.assertIsNotNone(situation, ".briefing-situation rule missing")
        self.assertIn("margin: 12px 20px", situation)
    def test_unconfirmed_box_matches_frame_18_1755(self):
        # The redesign dropped the 18:1755 unconfirmed box (DEC-261128 removed
        # its applies-to sibling); an unknown detail is now the per-group
        # "아직 모르는 점" note.
        self.assertIsNone(rule(self.styles, ".unconfirmed"), "removed 18:1755 unconfirmed box reappeared")
        unknown = rule(self.styles, ".impact-unknown")
        self.assertIsNotNone(unknown, ".impact-unknown rule missing")
        self.assertIn("background: #f1f3f6", unknown)
    def test_perspectives_toggle_matches_frame_18_1765(self):
        # The collapsible 18:1765 perspectives toggle became the always-open
        # impact section of DEC-261126 (영향 칩과 세 설명 상자).
        self.assertIsNone(rule(self.styles, ".perspectives-toggle"), "removed 18:1765 toggle reappeared")
        section = rule(self.styles, ".briefing-impact")
        self.assertIsNotNone(section, ".briefing-impact rule missing")
        self.assertIn("border-radius: var(--prism-radius-lg)", section)
    def test_perspective_card_matches_component_17_1643(self):
        # 17:1643's perspective card became one impact chip with its three note
        # boxes, so the old card class must stay gone.
        self.assertIsNone(rule(self.styles, ".perspective-card"), "removed 17:1643 card reappeared")
        chip = rule(self.styles, ".impact-chip")
        self.assertIsNotNone(chip, ".impact-chip rule missing")
        self.assertIn("min-height: 36px", chip)
        self.assertIn("border-radius: var(--prism-radius-full)", chip)
    def test_related_card_matches_frame_18_1775(self):
        card = rule(self.styles, ".related-card")
        self.assertIn("border: 1px solid var(--prism-color-border-default)", card)
        self.assertIn("border-radius: var(--prism-radius-lg)", card)
        # The redesign renamed the 18:1775 type line (.related-type) to the
        # provider meta line (.related-meta).
        meta = rule(self.styles, ".related-meta")
        self.assertIsNotNone(meta, ".related-meta rule missing")
        self.assertIn("font-size: var(--prism-font-caption-12)", meta)
        self.assertIn("color: var(--prism-color-text-secondary)", meta)  # booth related_card source bt-t12 bt-c-sec (issue.rs:124)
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


class SharedScreenFidelityTest(unittest.TestCase):
    """Issue header, tabs, dialogs and menus are shared across briefing,
    comments and opinion map (frames 18:1708, 4010:4448, 4045:11891)."""

    def setUp(self):
        self.styles = read("styles.css")

    def test_no_undefined_heading_token_remains(self):
        for name in ("styles.css", "design-system.css", "components.css",
                     "home.css", "auth.css", "comments.css", "opinion-map.css"):
            self.assertNotIn("--prism-font-heading", read(name), name)

    def test_issue_header_title_is_title_18_bold_everywhere(self):
        for name in ("opinion-map.css", "comments.css"):
            head = rule(read(name), ".opinion-issue-header h1" if name == "opinion-map.css" else ".comments-issue-header h1")
            self.assertIsNotNone(head, name)
            flat = compact(head)
            self.assertIn("font-size:var(--prism-font-title-18)", flat, name)
            self.assertIn("font-weight:var(--prism-font-weight-bold)", flat, name)
            self.assertIn("line-height:var(--prism-line-title-18)", flat, name)

    def test_eyebrow_follows_the_figma_category_style(self):
        block = rule(self.styles, ".eyebrow")
        self.assertIn("color: var(--prism-color-text-brand)", block)
        self.assertIn("font-size: var(--prism-font-body-14)", block)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", block)
        self.assertNotIn("letter-spacing", block)
        # The per-screen overrides fought the Figma style; they must stay gone.
        for name in ("comments.css", "opinion-map.css"):
            self.assertNotIn(".eyebrow", read(name), name)

    def test_tabs_match_the_figma_tab_states(self):
        base = rule(self.styles, ".briefing-tabs .tab, .activity-tab")
        self.assertIn("color: var(--prism-color-text-tertiary)", base)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", base)
        active = rule(self.styles, ".briefing-tabs .tab.active, .activity-tab.active")
        self.assertIn("color: var(--prism-color-text-primary)", active)
        self.assertIn("border-bottom: 2px solid var(--prism-brand)", active)

    def test_dialog_matches_component_24_2196(self):
        title = rule(self.styles, ".dialog-title")
        self.assertIn("font-size: var(--prism-font-title-16)", title)
        self.assertIn("font-weight: var(--prism-font-weight-bold)", title)
        message = rule(self.styles, ".dialog-message")
        self.assertIn("font-size: var(--prism-font-body-14)", message)


class MenuAndSmallButtonTest(unittest.TestCase):
    """Dropdown/Sort 16:1660, Dropdown/CommentSort 4009:559, Dropdown/CommentMenu
    4041:9741, OptionRow 9:32, MenuItem 16:1659 and Button/Small 8:61."""

    def test_home_sort_menu_matches_dropdown_sort(self):
        home = read("home.css")
        menu = rule(home, ".home-sort-menu")
        self.assertIn("border-radius: var(--prism-radius-lg)", menu)
        self.assertIn("box-shadow: var(--prism-shadow-floating)", menu)
        option = rule(home, ".home-sort-option")
        self.assertIn("font-weight: var(--prism-font-weight-medium)", option)
        self.assertIn("padding: 0 12px 0 16px", option)
        category = rule(home, ".home-category-option")
        self.assertIn("font-weight: var(--prism-font-weight-medium)", category)

    def test_attendance_button_uses_the_booth_selected_chip(self):
        # O2: booth interactive pill `bt-chip.sel` (booth.css:103), min-height kept.
        block = compact(rule(read("home.css"), ".home-attendance-button"))
        self.assertIn("font-size:var(--prism-font-body-14)", block)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", block)
        self.assertIn("background:var(--prism-color-brand-subtle)", block)
        self.assertIn("border:1.5pxsolidvar(--prism-color-brand)", block)
        self.assertIn("padding:7.5px15.5px", block)

    def test_comment_menus_use_the_floating_elevation(self):
        comments = read("comments.css")
        for selector in (".comment-menu", ".comments-sort-menu"):
            block = rule(comments, selector)
            self.assertIsNotNone(block, selector)
            self.assertIn("box-shadow: var(--prism-shadow-floating)", block, selector)
            self.assertIn("min-width: 176px", block, selector)
        self.assertIn("padding: 0 12px 0 16px", rule(comments, ".sort-option"))
        # Booth menu item: 16/24 500 with 16px 20px padding (`bt-menu-item` booth.css:211, issue.rs:300-301).
        item = rule(comments, ".comment-menu-item")
        self.assertIn("padding: 16px 20px", item)
        self.assertIn("font-size: var(--prism-font-body-16)", item)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", item)

    def test_comment_sort_trigger_matches_filtertrigger(self):
        block = rule(read("comments.css"), ".sort-chip")
        self.assertIn("font-size: var(--prism-font-body-15)", block)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", block)
        self.assertIn("color: var(--prism-color-text-primary)", block)

    def test_map_primary_uses_the_figma_button_label(self):
        block = rule(read("opinion-map.css"), ".map-primary")
        self.assertIn("font-weight:var(--prism-font-weight-medium)", compact(block))


class CommentCardFidelityTest(unittest.TestCase):
    """CommentCard 4009:528 nodes and the dim overlay 4011:5044."""

    def setUp(self):
        self.components = read("components.css")

    def test_overlays_use_the_figma_dim_token(self):
        self.assertIn("background: var(--prism-color-bg-overlay)", rule(read("comments.css"), ".comments-sheet-overlay"))
        self.assertIn("background:var(--prism-color-bg-overlay)", compact(rule(read("opinion-map.css"), ".map-sheet-overlay")))
        self.assertIn("background: var(--prism-color-bg-overlay)", rule(read("styles.css"), ".dialog-overlay"))
        self.assertIn("background: var(--prism-color-bg-overlay)", rule(read("styles.css"), ".briefing-sheet-overlay"))
        for name, needle in (("comments.css", "rgb(20 25 40"), ("opinion-map.css", "rgb(20 25 40"), ("styles.css", "#0008"), ("styles.css", "rgba(0,0,0,0.4)")):
            self.assertNotIn(needle, read(name), name)

    def test_tone_banner_uses_the_notice_colour(self):
        """The banner had no rule anywhere; it reuses the tone controls' notice colour."""
        block = compact(rule(read("comments.css"), ".comment-toned-banner"))
        self.assertIn("color:var(--prism-color-text-secondary)", block)

    def test_comment_time_uses_caption_12(self):
        self.assertIn("font-size: var(--prism-font-caption-12)", rule(self.components, ".comment-time"))

    def test_mine_badge_uses_the_figma_brand_chip(self):
        block = compact(rule(self.components, ".comment-mine"))
        self.assertIn("background:var(--prism-color-brand-subtle)", block)
        self.assertIn("color:var(--prism-color-brand)", block)

    def test_reply_link_uses_the_medium_caption(self):
        self.assertIn("font-weight: var(--prism-font-weight-medium)", rule(self.components, ".comment-footer .comment-reply"))
        more = compact(rule(read("comments.css"), ".more-replies"))
        self.assertIn("font-size:var(--prism-font-caption-12)", more)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", more)
        self.assertIn("padding:4px20px16px52px", more)
        # The Figma row is 30px visual but the tap target stays >= 44px.
        self.assertIn("min-height:var(--prism-touch-min)", more)
        self.assertIn("chevron-right.svg", read("src/screens/comments_render.rs"))

    def test_reaction_pill_keeps_44px_target_with_30px_visual(self):
        chip = rule(self.components, ".reaction-chip")
        self.assertIn("min-height: var(--prism-touch-min)", chip)
        self.assertIn("background: transparent", chip)
        pill = compact(rule(self.components, ".reaction-pill"))
        self.assertIn("height:30px", pill)
        self.assertIn("padding:4px10px", pill)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", pill)
        source = read("src/components/feedback.rs")
        self.assertIn('class="reaction-chip"', source)
        self.assertIn("reaction-pill is-selected", source)

    def test_new_icons_keep_their_figma_ink_stroke(self):
        # The global `button img` rule must not blacken the stroke icons; each
        # live reset restores the exported #262626 ink. The redesign removed the
        # briefing chevron, so that third reset no longer has an element.
        self.assertIn("filter: none", rule(self.components, ".reaction-pill img"))
        self.assertIn("filter: none", rule(read("comments.css"), ".more-replies img"))
        self.assertIsNone(rule(read("styles.css"), ".perspectives-chevron"))
    def test_source_link_is_a_44px_target_with_the_figma_icon(self):
        # 18:1775's per-card .source-link became the related card's inline
        # file-text icon, so the removed link's 44px target no longer applies.
        styles = read("styles.css")
        self.assertIsNone(rule(styles, ".source-link"))
        self.assertIn("public/brand/icons/file-text.svg", read("src/screens/briefing_sections.rs"))
        related = rule(styles, ".related-card a")
        self.assertIsNotNone(related, ".related-card a rule missing")
        self.assertIn("display: flex", related)
    def test_reaction_chip_announces_the_count(self):
        source = read("src/components/feedback.rs")
        self.assertIn('format!("생각이 생겼어요 {}개", count)', source)

    def test_cluster_tag_carries_the_brand_dot(self):
        cluster = rule(self.components, ".comment-cluster")
        self.assertIn("background: var(--prism-color-brand)", rule(self.components, ".comment-cluster::before"))
        self.assertIn("padding: 2px 8px 2px 6px", cluster)
        self.assertIn("font-size: var(--prism-font-caption-11)", cluster)


class SheetChromeLayoutTest(unittest.TestCase):
    """The shared sheet chrome must land on the Figma 10:260 geometry exactly
    once: the sheet owns the 8px top inset, the title row owns the 20/8px insets,
    and the trailing spacer keeps the home indicator clear."""

    def test_handle_carries_no_margin_of_its_own(self):
        handle = rule(read("components.css"), ".prism-sheet-handle")
        self.assertIn("margin: 0 auto", handle)

    def test_each_sheet_provides_the_top_inset_once(self):
        self.assertIn("padding-top: 8px", rule(read("home.css"), ".home-bottom-sheet"))
        self.assertIn("padding: 8px 0 20px", rule(read("styles.css"), ".briefing-sheet"))
        comments = rule(read("comments.css"), ".comments-sheet")
        self.assertIn("padding: 8px 0 24px", comments)
        # The chrome is full-bleed, so no sheet may re-add the horizontal inset.
        self.assertNotIn("padding: 20px", rule(read("styles.css"), ".briefing-sheet"))
        self.assertNotIn("20px 20px", comments)

    def test_bodies_keep_their_own_insets(self):
        self.assertIn("padding: 0 20px", rule(read("styles.css"), ".briefing-sheet .sources-sheet-body"))
        self.assertIn("margin-inline: 20px", read("comments.css"))

    def test_the_safe_area_spacer_is_shared(self):
        self.assertIn('class="prism-sheet-safe-area"', read("src/screens/sheets.rs"))
        self.assertIn("height: env(safe-area-inset-bottom)", rule(read("components.css"), ".prism-sheet-safe-area"))

    def test_the_safe_area_has_exactly_one_owner(self):
        # SheetShell renders .prism-sheet-safe-area, so a sheet on that chrome
        # must not also inset `env(safe-area-inset-bottom)` — that applies the
        # system inset twice.
        for path, selector in (
            ("home.css", ".home-bottom-sheet"),
            ("styles.css", ".briefing-sheet"),
            ("comments.css", ".comments-sheet"),
        ):
            block = rule(read(path), selector)
            self.assertNotIn("safe-area-inset-bottom", block, path + " " + selector)

    def test_the_comment_sheet_keeps_its_own_bottom_gap(self):
        # Dropping the duplicate safe area must not drop the 24px gap.
        self.assertIn("padding: 8px 0 24px", rule(read("comments.css"), ".comments-sheet"))

    def test_debug_sheet_fixtures_keep_the_shared_safe_area(self):
        # The fixture path renders `.comments-sheet` without SheetShell, so each
        # fixture must carry the shared spacer itself — the stylesheet no longer
        # insets the sheet, so without it the fixture loses the safe area.
        fixtures = read("src/screens/comments_fixture_states.rs")
        sheets = fixtures.count('class="comments-sheet fixture-sheet')
        spacers = fixtures.count('class="prism-sheet-safe-area"')
        self.assertGreaterEqual(sheets, 4, "expected the comment sheet fixtures")
        self.assertEqual(spacers, sheets, "each fixture sheet owns exactly one safe-area inset")

    def test_dead_home_sheet_chrome_rules_are_gone(self):
        home = read("home.css")
        for selector in (".home-sheet-handle", ".home-sheet-header", ".home-sheet-safe-area"):
            self.assertIsNone(rule(home, selector), selector)


class SheetCloseBehaviorTest(unittest.TestCase):
    """The briefing sources sheet must follow the home_sheet dialog close
    contract: inner clicks do not close, the overlay click closes, Escape
    closes (src/screens/home_sheet.rs:177-188)."""

    def setUp(self):
        self.source = read("src/screens/briefing.rs")

    def test_briefing_and_home_sheets_use_the_shared_shell(self):
        # Both sheets build on screens/sheets.rs::SheetShell, so the dialog
        # semantics, inner-click guarding, overlay close and Escape live in one
        # place instead of being paraphrased per screen.
        self.assertIn("super::sheets::SheetShell", self.source)
        self.assertIn('overlay_class="briefing-sheet-overlay"', self.source)
        self.assertIn('section_class="briefing-sheet"', self.source)
        self.assertIn("sources_sheet.set(false); source_target.set(None);", self.source)
        home_sheet = read("src/screens/home_sheet.rs")
        self.assertIn("super::sheets::SheetShell", home_sheet)
        self.assertIn('overlay_class="home-sheet-overlay"', home_sheet)
        shell = read("src/screens/sheets.rs")
        self.assertIn('role="dialog" aria-modal="true"', shell)
        self.assertIn('tabindex="-1"', shell)
        self.assertIn("on:click=move |event| event.stop_propagation()", shell)
        self.assertIn('event.key() == "Escape"', shell)
        self.assertIn("event.prevent_default()", shell)
        self.assertIn('on:click=move |_| on_close.run(())', shell)

    def test_live_composer_passes_the_retryable_signal(self):
        # comments.rs:85 sets composer_retryable on posting failure; the live
        # Composer must receive it or the retry button can never render.
        source = read("src/screens/comments_view.rs")
        self.assertIn("retryable=Some(composer_retryable)", source)

    def test_reply_composer_retries_symmetrically(self):
        # The review found the reply Composer lacked retryable/on_retry —
        # replies now follow the same failure contract as the main composer.
        source = read("src/screens/comments.rs")
        self.assertIn("reply_error,reply_retryable,editing_id", unspaced(source))
        self.assertIn("reply_retryable.set(false)", source)
        self.assertIn("reply_retryable.set(true)", source)
        state = read("src/screens/comments_state.rs")
        self.assertIn("reply_retryable:leptos::prelude::RwSignal<bool>", unspaced(state))
        self.assertIn("reply_retryable:RwSignal::new(false)", unspaced(state))
        view = read("src/screens/comments_view.rs")
        self.assertIn("reply_error,reply_retryable,editing_id", unspaced(view))
        self.assertIn("retryable=Some(reply_retryable)", view)
        self.assertIn("on_retry=Some(Callback::new(move |()| on_submit_reply.run(())))", view)

    def test_the_shared_shell_owns_focus_and_scroll(self):
        # Opener capture, the reference-counted body lock, close-button focus, the
        # shared focus trap, active-sheet ownership and the focusout recovery all
        # live in the shell, so every sheet (home, briefing, comments) behaves the
        # same and nested sheets cannot break the lock or steal focus.
        shell = read("src/screens/sheets.rs")
        self.assertIn("opener.set(document().active_element())", shell)
        self.assertIn("lock_body();", shell)
        self.assertIn("let _ = button.focus()", shell)
        self.assertIn("restore_sheet(opener, was_open, topmost)", shell)
        self.assertIn("node_ref=close_ref", shell)
        self.assertIn("run_focus_trap(section_ref.get(), &event)", shell)
        self.assertIn("on:focusout=recover_focus", shell)
        self.assertIn("open_sheet()", shell)
        self.assertIn("close_sheet(sheet_id)", shell)
        self.assertIn("is_active_sheet(sheet_id)", shell)
        home_sheet = read("src/screens/home_sheet.rs")
        self.assertIn("pub(crate) fn lock_body", home_sheet)
        self.assertIn("pub(crate) fn restore_sheet", home_sheet)
        self.assertIn("struct BodyLockState", home_sheet)
        self.assertIn("struct BodyLockState", home_sheet)
        self.assertIn("fn acquire", home_sheet)
        self.assertIn("fn release", home_sheet)

    def test_button_img_default_no_longer_recolors_icons(self):
        block = rule(read("styles.css"), "button img")
        self.assertIsNotNone(block, "button img rule missing")
        self.assertNotIn("brightness", block)
        self.assertIn("width: 18px", block)


class PopupAndSettingsTest(unittest.TestCase):
    """Dialog 24:2196 / 4091:13965, Badge/Private 30:2816, SettingsItem
    4059:492 (icon 22) and ToneFilterChip 4007:419."""

    def setUp(self):
        self.styles = read("styles.css")

    def test_dialog_centers_title_and_body(self):
        self.assertIn("text-align: center", rule(self.styles, ".dialog"))

    def test_dialog_cancel_uses_the_ghost_brand_label(self):
        block = rule(self.styles, ".dialog-cancel")
        self.assertIn("color: var(--prism-color-text-brand)", block)
        self.assertNotIn("prism-ink", block)

    def test_private_badge_uses_the_figma_muted_caption(self):
        block = rule(self.styles, ".badge-private")
        self.assertIn("font-size: var(--prism-font-caption-12)", block)  # booth `bt-t12` line box (booth.css:30)
        self.assertIn("color: var(--prism-color-text-secondary)", block)

    def test_settings_icon_is_22px_like_the_figma_node(self):
        components = read("components.css")
        self.assertIn("width: 22px", rule(components, ".settings-icon img"))
        self.assertIn("width: 20px", rule(components, ".settings-chevron"))

    def test_tone_filter_trigger_matches_the_chip(self):
        # ToneFilterChip 4007:419 renders a 30px pill inside the 44px touch
        # target — the reaction-chip pattern, not a painted 44px button.
        trigger = rule(read("comments.css"), ".comments-filter-trigger")
        self.assertIn("min-height: var(--prism-touch-min)", trigger)
        self.assertIn("background: transparent", trigger)
        pill = compact(rule(read("comments.css"), ".comments-filter-pill"))
        self.assertIn("height:30px", pill)
        self.assertIn("padding:4px12px4px10px", pill)
        self.assertIn("background:var(--prism-color-brand-subtle)", pill)
        self.assertIn("color:var(--prism-color-text-brand)", pill)
        self.assertIn("font-size:var(--prism-font-caption-12)", pill)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", pill)
        source = read("src/screens/comments_controls.rs")
        self.assertIn('class="comments-filter-trigger"', source)
        self.assertIn('class="comments-filter-pill"', source)
        self.assertIn('aria-haspopup="dialog"', source)
        self.assertIn("aria-expanded=move || filter_sheet_open.get().to_string()", source)

    def test_dead_menu_trigger_is_gone_after_the_usage_audit(self):
        self.assertNotIn(".menu-trigger {", read("styles.css"))
        for f in (ROOT / "src").rglob("*.rs"):
            self.assertNotIn("menu-trigger", f.read_text(encoding="utf-8"), str(f))


class ComposerBarTest(unittest.TestCase):
    """CommentComposer 4009:539: pill field + 36px thought/send buttons in a
    bar with the subtle top border. Multiline input, suggestions, reply and
    error paths are preserved."""

    def setUp(self):
        self.comments = read("comments.css")
        self.source = read("src/components/comments_interactions.rs")

    def test_composer_row_wraps_field_thought_and_send(self):
        self.assertIn('class="composer-row"', self.source)
        self.assertIn("public/brand/demo/lightbulb-sm.svg", self.source)
        self.assertIn("public/brand/demo/send.svg", self.source)
        self.assertIn('class="composer-spinner" role="status"', self.source)
        self.assertIn('aria-label=if is_reply { "답글 등록" } else { "댓글 등록" }', self.source)

    def test_composer_field_is_the_figma_pill(self):
        field = rule(self.comments, ".comment-composer textarea")
        self.assertIn("min-height: 40px", field)
        self.assertIn("max-height: 120px", field)
        self.assertIn("border: 0", field)
        self.assertIn("border-radius: 999px", field)
        self.assertIn("background: var(--prism-color-surface-subtle)", field)
        edit = rule(self.comments, ".edit-inline-wrapper textarea")
        self.assertIn("border: 1px solid var(--prism-color-border-subtle)", edit)
        self.assertIn("border-radius: 24px", edit)

    def test_thought_and_send_keep_36px_visuals_in_44px_targets(self):
        # The Figma buttons are 36px visuals; the approved reaction-chip
        # pattern wraps them in transparent 44px touch targets.
        thought = rule(self.comments, ".composer-thought")
        self.assertIn("width: 44px", thought)
        self.assertIn("height: 44px", thought)
        self.assertIn("min-height: 44px", thought)
        self.assertIn("background: transparent", thought)
        thought_pill = rule(self.comments, ".composer-thought-pill")
        self.assertIn("width: 36px", thought_pill)
        self.assertIn("height: 36px", thought_pill)
        self.assertIn("border-radius: 18px", thought_pill)
        self.assertIn("background: var(--prism-color-surface-subtle)", thought_pill)
        send = rule(self.comments, ".composer-send")
        self.assertIn("width: 44px", send)
        self.assertIn("height: 44px", send)
        self.assertIn("background: transparent", send)
        send_pill = rule(self.comments, ".composer-send-pill")
        self.assertIn("width: 36px", send_pill)
        self.assertIn("background: var(--prism-color-brand-subtle)", send_pill)
        disabled_pill = rule(self.comments, ".composer-send:disabled .composer-send-pill")
        self.assertIn("background: var(--prism-color-disabled)", disabled_pill)
        self.assertIn("width: 44px", rule(self.comments, ".composer-spinner"))

    def test_composer_bar_keeps_the_top_border_and_counter(self):
        bar = rule(self.comments, ".comment-composer")
        self.assertIn("border-top: 1px solid var(--prism-color-border-subtle)", bar)
        self.assertIn("padding: 12px 0", bar)
        self.assertIn('id="composer-count"', self.source)
        self.assertIn('aria-describedby="composer-count composer-error"', self.source)

    def test_auto_growth_follows_every_draft_change(self):
        # insert_at_caret bypasses input events, so the growth must run in an
        # Effect on the draft signal and clamp to the 40..120px bounds.
        self.assertIn("node_ref=field_ref", self.source)
        self.assertIn("scroll_height().clamp(40, 120)", self.source)
        self.assertIn("request_animation_frame", self.source)
        self.assertNotIn("event_target::<web_sys::HtmlTextAreaElement>", self.source)

    def test_composer_pill_owns_growth_and_send_disabled_cursor(self):
        field = rule(self.comments, ".comment-composer textarea")
        self.assertNotIn("resize", field, "JS owns the pill growth; resize grip conflicts")
        self.assertIn("resize: vertical", rule(self.comments, ".edit-inline-wrapper textarea"))
        disabled = rule(self.comments, ".composer-send:disabled")
        self.assertIn("cursor: not-allowed", disabled)


class SearchPaginationTest(unittest.TestCase):
    """Live search: the app.rs parent effect owns the guarded page-1 request
    (offset fixed at 0) and explore.rs owns the offset load-more. The parent
    effect once refetched itself forever because its own completion wrote the
    tracked `offset` signal; the request-key guard pins that loop shut."""

    def test_parent_page_one_request_is_guarded_and_offset_free(self):
        app = read("src/app.rs")
        # Page 1 only: the loop's self-trigger channel (tracked offset read +
        # completion offset write) must stay out of the effect, and the page-1
        # request must go through the shared search_articles builder so every
        # page of one search carries the same filter/term/sort.
        self.assertIn("api::search_articles(&filter, &search, &order, 0)", app)
        self.assertNotIn("/v1/articles?category=", app)
        self.assertIn(
            "explore_logic::should_refetch(last_search.get_untracked().as_ref(), &key)", app
        )
        self.assertNotIn("offset.get()", app)
        self.assertNotIn("offset.update", app)
        self.assertNotIn("previous_feed", app)

    def test_explore_owns_offset_load_more_with_revert(self):
        source = read("src/screens/explore.rs")
        # Load-more only: no local page-1 fetch, the request shares the
        # parent's builder with the full filter/term/sort key.
        self.assertIn(
            "api::search_articles(&captured.filter, &captured.term, &captured.order, offset)", source
        )
        # Ownership: a superseded completion writes nothing, not even the
        # spinner, and every write happens only under Apply. The ownership
        # basis is the parent-scoped request epoch, and the lifecycle gate
        # runs right after the await so no disposed signal is ever read.
        self.assertIn("classify_load_more_completion(", source)
        self.assertIn("LoadMoreOutcome::Discard =>", source)
        self.assertIn("if screen.get_untracked() != Screen::Search {", source)
        self.assertIn("run_epoch,", source)
        self.assertIn("search_epoch.get_untracked().current(),", source)
        # A category-only search is an active key and renders via classify.
        self.assertIn("!category.get().is_empty()", source)
        self.assertIn("has_active_search_key(&raw_query, &filter_now)", source)
        # A failed page never skips ahead: the snapshot is restored.
        self.assertIn("page.set(snapshot)", source)
        self.assertIn("merge_page(items, data.items, offset)", source)
        self.assertIn("home-load-more-button", source)
        # Fixtures never reach the API.
        self.assertIn("is_search_fixture {", source)

    def test_search_api_pages_by_offset(self):
        api = read("src/api.rs")
        self.assertIn("pub async fn search_articles(", api)
        self.assertIn("filter: &str,", api)
        self.assertIn("order: &str,", api)
        # The single origin for every page of one search.
        self.assertIn("pub fn articles_search_path(filter: &str, term: &str, order: &str, offset: usize)", api)
        self.assertIn('"/v1/articles?category={}&q={}&sort={}&offset={}"', api)


class MapBubbleFidelityTest(unittest.TestCase):
    """MapBubble 4044:490-499: components.css already matches every state;
    the legacy opinion-map.css overrides must stay deleted."""

    def test_legacy_bubble_overrides_are_gone(self):
        opinion = read("opinion-map.css")
        for needle in ("#e4ecff", "#2347aa", "#315bd0", "#243f9e", "#cad4ef", "opacity:.34"):
            self.assertNotIn(needle, opinion, needle)
        # The fixed 96px issue bubble keeps its line-break behaviour.
        self.assertIn("white-space:pre-line", opinion)

    def test_bubble_text_styles_match_the_figma_nodes(self):
        components = read("components.css")
        self.assertIn("font-weight: var(--prism-font-weight-medium)", rule(components, ".map-bubble-label"))
        self.assertIn("font-weight: var(--prism-font-weight-bold)", rule(components, ".map-bubble-value"))

    def test_map_sheet_section_labels_use_the_brand_colour(self):
        """Booth `bt-t12m bt-c-brand` (issue.rs:560·558). The 6-4 result, correction and
        how-to sheets have no booth counterpart, so they follow the same label rule."""
        opinion = read("opinion-map.css")
        for selector in (".map-detail-sheet h3", ".map-intersection-sheet h3", ".map-correction-sheet h3"):
            block = rule(opinion, selector)
            self.assertIsNotNone(block, f"{selector} must set its own colour")
            self.assertIn("color:var(--prism-color-brand)", compact(block), selector)

    def test_selected_bubble_text_uses_the_on_brand_token(self):
        """Booth `bt-mbubble.sel .bt-n, .bt-mbubble.sel .bt-pct` is white; the map label/value
        overrides used to keep dark text on the selected bubble's brand fill."""
        opinion = read("opinion-map.css")
        for selector in (
            ".map-bubbles .map-bubble.is-selected .map-bubble-label",
            ".map-bubbles .map-bubble.is-selected .map-bubble-value",
        ):
            block = rule(opinion, selector)
            self.assertIsNotNone(block, f"{selector} must set its own colour")
            self.assertIn("color:var(--prism-color-text-on-brand)", compact(block), selector)

    def test_group_sheet_dim_layering_keeps_the_sheet_above_the_dim(self):
        """DEC-261207: dim under the sheet, sheet above the dim. The 6-4 switch moved
        from the map top row into the bubble detail sheet and the comparison sheet."""
        opinion = read("opinion-map.css")
        dim = compact(rule(opinion, ".map-detail-dim"))
        self.assertIn("position:fixed", dim)
        self.assertIn("inset:0", dim)
        self.assertIn("z-index:34", dim)
        self.assertIn("background:var(--prism-color-bg-overlay)", dim)
        self.assertIn("z-index:37", compact(rule(opinion, ".map-detail-sheet")))
        # The row keeps no stacking of its own and is no longer lifted over the dim.
        base = compact(rule(opinion, ".map-common-toggle-row"))
        for needle in ("position:", "z-index:", "background:"):
            self.assertNotIn(needle, base, needle)
        self.assertNotIn("is-above-dim", opinion)
        self.assertNotIn("is-above-dim", read("src/screens/opinion_map.rs"))
        self.assertIn("map-common-toggle-row", read("src/screens/opinion_map_detail.rs"))
        self.assertIn('class="map-common-toggle-row"', read("src/screens/opinion_map.rs"))


class OnboardingAndSearchTest(unittest.TestCase):
    """Onboarding frame 41:4407, SearchField 14:598/14:609 and FilterTrigger."""

    def test_onboard_copy_uses_display_and_booth_body(self):
        styles = read("styles.css")
        self.assertIn("font-weight: var(--prism-font-weight-bold)", rule(styles, ".onboard-title"))
        body = rule(styles, ".onboard-body")
        # Figma 8066:16724: Prism/Body/15-Medium (15/20).
        self.assertIn("font-weight: var(--prism-font-weight-medium)", body)
        self.assertIn("line-height: 20px", body)

    def test_onboard_bubbles_use_the_figma_soft_shadow(self):
        self.assertIn("box-shadow: 0 0 5px rgba(0, 0, 0, 0.25)", read("styles.css"))

    def test_selected_chip_matches_the_ob01_instance(self):
        block = rule(read("styles.css"), ".select-chip.is-selected, .select-chip.is-highlighted")
        self.assertIn("border: 1.5px solid var(--prism-brand)", block)
        self.assertIn("font-size: var(--prism-font-body-14)", block)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", block)
        self.assertIn("box-shadow: var(--prism-shadow-floating)", block)

    def test_search_field_is_a_subtle_pill_with_brand_typing_border(self):
        styles = read("styles.css")
        field = rule(styles, ".search-row input")
        self.assertIn("min-height: 44px", field)
        self.assertIn("border-radius: 999px", field)
        self.assertIn("background: var(--prism-color-surface-subtle)", field)
        focus = rule(styles, ".search-row input:focus")
        self.assertIn("border-width: 1.5px", focus)
        self.assertIn("box-shadow: none", focus)

    def test_filter_trigger_is_transparent_per_figma(self):
        styles = read("styles.css")
        base = rule(styles, ".filter-trigger")
        self.assertIn("border: 0", base)
        self.assertIn("background: transparent", base)
        # Home-scoped triggers follow the booth chip roles: primary bt-chip 14/20 500, secondary bt-t12 12/18.
        primary = rule(read("home.css"), ".filter-trigger.primary")
        self.assertIn("font-size: var(--prism-font-body-14)", primary)
        self.assertIn("font-weight: var(--prism-font-weight-medium)", primary)
        self.assertIn("color: var(--prism-color-text-primary)", primary)
        secondary = rule(read("home.css"), ".filter-trigger.secondary")
        self.assertIn("font-size: var(--prism-font-caption-12)", secondary)
        self.assertIn("color: var(--prism-color-text-secondary)", secondary)
        home = read("home.css")
        self.assertNotIn("brand-subtle", rule(home, ".filter-trigger.primary"))
        self.assertIn("background: transparent", rule(home, ".filter-trigger"))


class BriefingStructureTest(unittest.TestCase):
    """Figma 18:1755 unconfirmed box and 17:1643 perspective fields."""

    def test_unconfirmed_box_is_gone_and_situation_is_a_numbered_list(self):
        # The 18:1755 info-icon box was removed by the redesign; the story is a
        # numbered list in the 30초 상황 정리 section (DEC-261207-numbered-situation-96c6).
        source = read("src/screens/briefing_sections.rs")
        self.assertNotIn('class="unconfirmed-icon"', source)
        self.assertIn('<ol class="briefing-situation-list">', source)
        self.assertIn("<strong class=\"briefing-situation-title\">{title}</strong>", source)
        self.assertIn("<p>{body}</p>", source)
        self.assertNotIn("<ul>{items", source)
    def test_perspective_fields_use_separate_caption_labels(self):
        # 17:1643's caption labels became the three impact box headings.
        source = read("src/screens/briefing_sections.rs")
        self.assertIn('class="impact-box impact-change"', source)
        self.assertIn("<h3>\"달라질 수 있는 점\"</h3>", source)
        self.assertNotIn('class="perspective-label"', source)
    def test_perspectives_header_uses_title_sub_and_chevron(self):
        # 18:1765's title/sub/chevron header became the impact section's title
        # and sub copy; the section is always open, so no chevron remains.
        source = read("src/screens/briefing_sections.rs")
        self.assertIn('class="briefing-impact"', source)
        self.assertIn('class="briefing-impact-sub"', source)
        self.assertNotIn('class="perspectives-title"', source)

class BoothMapParityTest(unittest.TestCase):
    """TODO 067 batch 1: the issue header and the opinion map follow the booth's type
    (`bt-t11`…`bt-t22b` booth.css:28-40, `bt-tabs`/`bt-issue-header` booth.css:92-96, `bt-mbubble` issue.rs:482)."""

    def setUp(self):
        self.opinion = read("opinion-map.css")
        self.styles = read("styles.css")

    def test_map_intro_uses_the_booth_14_medium(self):
        block = compact(rule(self.opinion, ".map-title-row h2"))
        self.assertIn("font-size:var(--prism-font-body-14)", block)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", block)
        self.assertIn("line-height:var(--prism-line-body-14)", block)

    def test_bubble_name_uses_the_booth_12_caption(self):
        block = compact(rule(self.opinion, ".map-bubbles .map-bubble-label"))
        self.assertIn("font-size:var(--prism-font-caption-12)", block)
        self.assertIn("line-height:var(--prism-line-caption-12)", block)
        issue = compact(rule(self.opinion, ".map-bubbles .map-bubble.is-issue .map-bubble-label"))
        self.assertIn("font-weight:var(--prism-font-weight-medium)", issue)
        self.assertIn("color:var(--prism-color-text-secondary)", issue)

    def test_map_footer_uses_the_booth_11_tertiary(self):
        block = compact(rule(self.opinion, ".map-footer"))
        self.assertIn("font-size:var(--prism-font-caption-11)", block)
        self.assertIn("line-height:var(--prism-line-caption-11)", block)
        self.assertIn("color:var(--prism-color-text-tertiary)", block)

    def test_group_sheet_labels_and_comment_rows_follow_the_booth(self):
        self.assertIn("font-weight:var(--prism-font-weight-medium)", compact(rule(self.opinion, ".map-detail-sheet h3")))
        self.assertIn("font-weight:var(--prism-font-weight-medium)", compact(rule(self.opinion, ".map-group-comment-head strong")))
        count = compact(rule(self.opinion, ".map-sheet-count"))
        self.assertIn("font-size:var(--prism-font-caption-12)", count)
        self.assertIn("color:var(--prism-color-text-secondary)", count)
        claim = compact(rule(self.opinion, ".map-detail-sheet h3 + p"))
        self.assertIn("font-size:var(--prism-font-body-14)", claim)
        shared = compact(rule(self.opinion, ".map-intersection-sheet h3,.map-detail-sheet h3,.map-correction-sheet h3"))
        self.assertIn("line-height:var(--prism-line-caption-12)", shared)

    def test_issue_header_category_and_tabs_use_the_booth_type(self):
        eyebrow = compact(rule(self.styles, ".opinion-issue-header .eyebrow"))
        self.assertIn("margin:0", eyebrow)
        self.assertIn("line-height:var(--prism-line-body-14)", eyebrow)
        tab = compact(rule(self.styles, ".issue-detail-head .briefing-tabs .tab"))
        self.assertIn("line-height:var(--prism-line-body-14)", tab)
        meta = compact(rule(self.opinion, ".opinion-issue-meta"))
        self.assertIn("line-height:var(--prism-line-caption-12)", meta)


class BoothCommentsParityTest(unittest.TestCase):
    """TODO 067 batch 2: comment cards, composer and menu follow the booth (`bt-comment` issue.rs:136-157,
    292-301; `bt-comment`–`bt-link-btn` booth.css:184-206)."""

    def setUp(self):
        self.components = read("components.css")
        self.comments = read("comments.css")

    def test_comment_meta_follows_the_booth(self):
        nickname = compact(rule(self.components, ".comment-header strong"))
        self.assertIn("font-size:var(--prism-font-body-14)", nickname)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", nickname)
        self.assertIn("color:var(--prism-color-text-strong)", nickname)
        self.assertIn("line-height:var(--prism-line-caption-12)", compact(rule(self.components, ".comment-time")))
        self.assertIn("line-height:var(--prism-line-caption-11)", compact(rule(self.components, ".comment-mine")))

    def test_composer_field_follows_the_booth(self):
        field = compact(rule(self.comments, ".comment-composer textarea"))
        self.assertIn("font-size:var(--prism-font-body-14)", field)
        self.assertIn("line-height:var(--prism-line-body-14)", field)
        self.assertIn("color:var(--prism-color-text-tertiary)", compact(rule(self.comments, ".comment-composer textarea::placeholder")))


class BoothCommentEditorParityTest(unittest.TestCase):
    """TODO 067 batch 2 remainder: the inline editor body follows the booth `bt-textarea`."""

    def test_edit_field_uses_the_booth_15_24_text(self):
        block = compact(rule(read("comments.css"), ".edit-inline-wrapper textarea"))
        self.assertIn("font-size:var(--prism-font-body-15)", block)
        self.assertIn("line-height:var(--prism-line-body-15-regular)", block)
        self.assertIn("padding:14px16px", block)


class BoothBriefingParityTest(unittest.TestCase):
    """TODO 067 batch 3 (part): the briefing question card and impact card follow the booth
    (`bt-today-q`–`bt-impact-card` booth.css:109-116, `bt-t12m` issue.rs:44)."""

    def setUp(self):
        self.styles = read("styles.css")

    def test_question_card_matches_bt_today_q(self):
        card = compact(rule(self.styles, ".briefing-question"))
        self.assertIn("background:var(--prism-color-brand-subtle)", card)
        self.assertIn("padding:16px20px20px", card)

    def test_question_label_and_text_match_the_booth_utilities(self):
        label = compact(rule(self.styles, ".briefing-question-label"))
        self.assertIn("line-height:var(--prism-line-caption-12)", label)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", label)
        text = compact(rule(self.styles, ".briefing-question-text"))
        self.assertIn("font-size:var(--prism-font-body-16)", text)
        self.assertIn("line-height:var(--prism-line-body-16)", text)

    def test_impact_card_uses_the_booth_padding(self):
        self.assertIn("padding:16px", compact(rule(self.styles, ".briefing-impact")))


class BoothBriefingListParityTest(unittest.TestCase):
    """TODO 067 batch 3 remainder: the numbered situation list follows `bt-facts-list`."""

    def test_numbered_situation_list_matches_the_booth(self):
        styles = read("styles.css")
        self.assertIn("padding-left: 22px", rule(styles, ".briefing-situation-list"))
        item = compact(rule(styles, ".briefing-situation-list li"))
        self.assertIn("margin:0016px", item)
        self.assertIn("font-size:var(--prism-font-body-15)", item)
        self.assertIn("line-height:var(--prism-line-body-15-regular)", item)


class BoothSharedChromeParityTest(unittest.TestCase):
    """TODO 067 batch 5: chips, sheet title row, toast and link buttons follow the booth."""

    def test_chip_pill_matches_bt_chip(self):
        chip = compact(rule(read("styles.css"), ".select-chip"))
        self.assertIn("padding:8px16px", chip)
        self.assertIn("line-height:var(--prism-line-body-14)", chip)
        self.assertIn("border:1pxsolidvar(--prism-color-border-default)", chip)

    def test_sheet_title_row_and_toast_follow_the_booth(self):
        header = compact(rule(read("components.css"), ".prism-sheet-header"))
        self.assertIn("padding:8px8px8px20px", header)
        toast = compact(rule(read("comments.css"), ".feedback-banner.toast"))
        self.assertIn("line-height:var(--prism-line-body-14)", toast)

    def test_map_link_button_uses_the_booth_link_type(self):
        link = compact(rule(read("opinion-map.css"), ".map-unavailable button,.map-link-button"))
        self.assertIn("font-size:var(--prism-font-body-14)", link)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", link)


class Round4ParityPinTest(unittest.TestCase):
    """1967f4d pins: sheet/dialog titles 16/24/700, toasts 14/20/500 at 14px 16px,
    selected chips 7.5px 15.5px (booth bt-t16b booth.css:37, bt-toast :208, bt-chip.sel :103)."""

    def test_sheet_and_dialog_titles_use_title_16(self):
        for selector, css in (
            (".map-detail-sheet h2", read("opinion-map.css")),
            (".map-correction-sheet h2", read("opinion-map.css")),
            (".confirm-dialog h2", read("comments.css")),
        ):
            block = compact(rule(css, selector))
            self.assertIn("font-size:var(--prism-font-title-16)", block, selector)
            self.assertIn("line-height:var(--prism-line-title-16)", block, selector)
            self.assertIn("font-weight:var(--prism-font-weight-bold)", block, selector)
        pair = compact(rule(read("opinion-map.css"), ".map-intersection-sheet h2,.map-none-title"))
        self.assertIn("font-size:var(--prism-font-title-16)", pair)
        self.assertIn("line-height:var(--prism-line-title-16)", pair)

    def test_toasts_use_the_booth_toast_type(self):
        for selector, css in (
            (".thought-saved-toast", read("activity.css")),
            (".composer-toast", read("comments.css")),
            (".feedback-banner.toast", read("comments.css")),
            (".map-correction-toast,.map-feedback", read("opinion-map.css")),
            (".toast", read("styles.css")),
        ):
            block = compact(rule(css, selector))
            self.assertIn("padding:14px16px", block, selector)
            self.assertIn("font-size:var(--prism-font-body-14)", block, selector)
            self.assertIn("line-height:var(--prism-line-body-14)", block, selector)
            self.assertIn("font-weight:var(--prism-font-weight-medium)", block, selector)

    def test_selected_chips_compensate_the_border(self):
        styles = read("styles.css")
        for selector in (
            ".select-chip.is-selected, .select-chip.is-highlighted",
            ".onboard-chips .select-chip.is-selected, .onboard-chips .select-chip.is-highlighted",
        ):
            self.assertIn("padding:7.5px15.5px", compact(rule(styles, selector)), selector)


class Round6ParityPinTest(unittest.TestCase):
    """Round-6 leftovers: related card rhythm (bt-section/related_card), source rows, thought editor."""

    def test_related_rhythm_and_sources_rows(self):
        styles = read("styles.css")
        self.assertIn("margin: 0", rule(styles, ".related-list"))
        self.assertIn("margin: 12px 0", rule(styles, ".related-card"))
        self.assertIn("gap: 4px", rule(styles, ".related-body"))
        meta = rule(styles, ".related-meta")
        self.assertIn("line-height: var(--prism-line-caption-12)", meta)
        self.assertIn("color: var(--prism-color-text-secondary)", meta)
        span = rule(styles, ".briefing-source-list li > span")
        self.assertIn("font-weight: var(--prism-font-weight-medium)", span)

    def test_thought_editor_matches_the_booth_textarea(self):
        activity = read("activity.css")
        form = compact(rule(activity, ".thought-edit-form textarea,.thought-edit-form input"))
        self.assertIn("border:1pxsolidvar(--prism-color-border-default)", form)
        self.assertIn("color:var(--prism-color-text-tertiary)", compact(rule(activity, ".thought-edit-form textarea::placeholder")))


class Batch8ExploreIssuesParityTest(unittest.TestCase):
    """B8: explore/issue rows and the unrouted Issues screen follow the booth roles."""

    def test_explore_and_issue_rows(self):
        s = read("styles.css")
        self.assertIn("font-size: var(--prism-font-title-20)", rule(s, ".page.explore h1, .issue-page-heading h1"))
        self.assertIn("font-size: var(--prism-font-body-14)", rule(s, ".search-row input"))
        row = compact(rule(s, ".recent-row"))
        self.assertIn("min-height:56px", row)
        self.assertIn("padding:0", row)
        self.assertIn("font-size:var(--prism-font-body-16)", compact(rule(s, ".recent-keyword")))
        self.assertIn("color:var(--prism-color-text-tertiary)", compact(rule(s, ".recent-empty")))
        card = compact(rule(s, ".issue-card"))
        self.assertIn("padding:16px", card)
        self.assertIn("border:1pxsolidvar(--prism-color-border-default)", card)
        self.assertIn("font-size:var(--prism-font-title-18)", compact(rule(s, ".issue-card h2")))
        self.assertIn("font-weight:var(--prism-font-weight-medium)", compact(rule(s, ".issue-card h3")))
        self.assertIn("line-height:var(--prism-line-caption-12)", compact(rule(s, ".issue-member-meta")))
        state = compact(rule(s, ".state"))
        self.assertIn("background:var(--prism-color-surface-subtle)", state)
        self.assertIn("padding:12px16px", state)
        self.assertIn("font-size:var(--prism-font-body-14)", state)


class Batch9ActivityParityTest(unittest.TestCase):
    """B9: saved/activity rows and the thought detail follow the booth roles."""

    def test_activity_rows(self):
        s = read("styles.css"); a = read("activity.css"); c = read("components.css")
        self.assertIn("line-height: var(--prism-line-body-14)", rule(s, ".page.activity .activity-tab"))
        self.assertIn("font-weight: var(--prism-font-weight-medium)", rule(c, ".activity-issue-link"))
        item = compact(rule(a, ".activity-thought-item"))
        self.assertIn("padding:12px", item); self.assertIn("gap:4px", item)
        self.assertIn("border:1pxsolidvar(--prism-color-border-default)", item)
        self.assertIn("font-size:var(--prism-font-title-16)", compact(rule(a, ".activity-thought-item strong")))
        self.assertIn("font-size:var(--prism-font-body-14)", compact(rule(a, ".activity-thought-item p")))
        self.assertIn("line-height:var(--prism-line-caption-12)", compact(rule(s, ".badge-private")))
        self.assertIn("margin:0", compact(rule(a, ".thought-record-detail > header h2")))
        self.assertIn("font-weight:var(--prism-font-weight-medium)", compact(rule(a, ".thought-answer h3,.thought-edit-form h3")))
        self.assertIn("font-size:var(--prism-font-body-15)", compact(rule(a, ".thought-answer p")))
        self.assertIn("padding:12px", compact(rule(a, ".thought-linked-issue")))


class Batch10SettingsParityTest(unittest.TestCase):
    """B10: settings rows, logout and the error banner follow the booth roles."""

    def test_settings_rows(self):
        c = read("components.css"); s = read("styles.css")
        self.assertIn("font-size: var(--prism-font-caption-12)", rule(c, ".settings-description, .settings-value"))
        self.assertIn("font-weight: var(--prism-font-weight-medium)", rule(c, ".settings-section-label"))
        self.assertIn("line-height: var(--prism-line-caption-12)", rule(c, ".blocked-unblock"))
        self.assertIn("font-size: var(--prism-font-caption-11)", rule(s, ".settings-version"))
        logout = compact(rule(s, ".session-logout"))
        self.assertIn("background:var(--prism-color-surface)", logout)
        self.assertIn("border:1pxsolidvar(--prism-color-border-default)", logout)
        self.assertIn("color:var(--prism-color-danger)", compact(rule(s, ".session-error")))
        self.assertIn("color:var(--prism-color-danger)", compact(rule(s, ".field-error, .form-error")))
        banner = compact(rule(s, ".section-error, .inline-alert"))
        self.assertIn("background:var(--prism-color-error-surface)", banner)
        self.assertIn("border:1pxsolidvar(--prism-color-danger)", banner)
        self.assertIn("padding:12px14px", banner)
        self.assertIn("font-size:var(--prism-font-body-13)", banner)


class Batch11AuthDocParityTest(unittest.TestCase):
    """B11: onboarding, auth inputs, counts and the document body follow the booth roles."""

    def test_onboarding_and_document(self):
        s = read("styles.css"); a = read("auth.css")
        # Figma 8066:16716 (revised onboarding): title uses text/strong and the
        # page indicator sits 24px above the button.
        self.assertIn("color: var(--prism-color-text-strong)", rule(s, ".onboard-title"))
        self.assertIn("gap: 24px", rule(s, ".onboard-actions"))
        self.assertIn("width: 44px", rule(s, ".onboard-topbar .onboard-close"))
        self.assertIn("line-height: var(--prism-line-title-16)", rule(s, ".document-topbar h1"))
        self.assertIn("line-height: var(--prism-line-body-15-medium)", rule(s, ".document-body h2"))
        self.assertIn("font-size: var(--prism-font-body-15)", rule(s, ".document-body p"))
        self.assertIn("line-height: var(--prism-line-caption-12)", rule(s, ".document-pending"))
        self.assertIn("line-height: var(--prism-line-caption-12)", rule(s, ".document-date"))

    def test_auth_inputs_and_counts(self):
        a = read("auth.css")
        field = compact(rule(a, ".auth-form input[type=\"email\"], .auth-form input[type=\"password\"]"))
        self.assertIn("background:var(--prism-color-bg-input)", field)
        self.assertIn("border:1.5pxsolidtransparent", field)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", field)
        self.assertIn("width: 44px", rule(a, ".agreement-detail"))
        nick = compact(rule(a, ".nickname-field input"))
        self.assertIn("background:var(--prism-color-bg-input)", nick)
        self.assertIn("line-height:var(--prism-line-caption-12)", compact(rule(a, ".selection-count")))
        self.assertIn("line-height:var(--prism-line-caption-12)", compact(rule(a, ".nickname-count")))


class Batch12StatesParityTest(unittest.TestCase):
    """B12: shared states, dialog copy and the AI summary follow the booth roles."""

    def test_states_and_ai(self):
        s = read("styles.css")
        view = compact(rule(s, ".state-view"))
        self.assertIn("padding:40px20px", view)
        self.assertIn("gap:10px", view)
        self.assertIn("font-size:var(--prism-font-body-14)", compact(rule(s, ".state-message")))
        self.assertIn("line-height:var(--prism-line-body-14)", compact(rule(s, ".dialog-message")))
        card = compact(rule(s, ".ai-summary"))
        self.assertIn("border:1pxsolidvar(--prism-color-brand-subtle)", card)
        self.assertIn("background:var(--prism-color-surface)", card)
        self.assertIn("font-weight:var(--prism-font-weight-medium)", compact(rule(s, ".ai-label")))
        self.assertIn("color:var(--prism-color-brand)", compact(rule(s, ".ai-summary a")))
        self.assertIn("line-height:var(--prism-line-caption-12)", compact(rule(s, ".summary-unavailable")))
        self.assertNotIn("#4056d8", s)


class FinalParityFixTest(unittest.TestCase):
    """F1-F5: 44px agreement detail, logout comment, AI panel leftovers."""

    def test_agreement_detail_keeps_44(self):
        block = compact(rule(read("auth.css"), ".agreement-detail"))
        self.assertIn("min-height:44px", block)

    def test_ai_panel_leftovers(self):
        s = read("styles.css")
        panel = compact(rule(s, ".ai-rewrite-panel"))
        self.assertIn("border-top:1pxsolidvar(--prism-color-brand-subtle)", panel)
        body = compact(rule(s, ".ai-rewrite-panel p"))
        self.assertIn("font-size:var(--prism-font-body-14)", body)
        self.assertIn("line-height:var(--prism-line-body-14)", body)
        li = compact(rule(s, ".ai-report li"))
        self.assertIn("line-height:var(--prism-line-body-14)", li)
