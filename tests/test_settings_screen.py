"""Pin the confirmed Settings destinations and their lifetime contracts: the
recommendation personalization toggle, the public nickname editor, the public
notices list (GET /v1/notices, DEC-261123-api-notices-5e1b), the account/logout entry, and the session-owned write slots
and logout request state. Stdlib only so it runs anywhere."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

SETTINGS_MODULE = (
    "src/screens/settings.rs",
    "src/screens/settings_logic.rs",
    "src/screens/settings_actions.rs",
    "src/screens/settings_nickname.rs",
    "src/screens/settings_version.rs",
    "src/screens/settings_state.rs",
    "src/screens/settings_notices.rs",
    "src/screens/settings_slots.rs",
)


def read(relative):
    return (ROOT / relative).read_text(encoding="utf-8")


def unspaced(text):
    """Source with all whitespace removed: rustfmt wraps the settings chains."""
    return re.sub(r"\s+", "", text)


def settings_module():
    """The whole Settings module: screen markup, state machine and requests."""
    return "\n".join(read(path) for path in SETTINGS_MODULE)


class SettingsScreenTest(unittest.TestCase):
    def test_settings_exposes_every_confirmed_destination(self):
        settings = read("src/screens/settings.rs")
        # MVP simplified Settings: 닉네임 / 약관·정책 / 문의하기 / 버전 정보.
        for label in ("약관·정책", "문의하기", "버전 정보", "공개 닉네임"):
            with self.subTest(label=label):
                self.assertIn(label, settings)
        module = settings_module()
        for variant in (
            "SettingsView::Policy",
            "SettingsView::Nickname",
            # Retained-but-unreachable destinations (D2 post-deadline deletion).
            "SettingsView::Blocks",
            "SettingsView::Recommendation",
            "SettingsView::Notices",
            "SettingsView::Account",
        ):
            with self.subTest(variant=variant):
                self.assertIn(variant, module)
        # The support row stays disabled until the URL is decided (D7).
        self.assertIn("aria-disabled=\"true\"", settings)

    def test_recommendation_toggle_is_wired_to_the_api_contract(self):
        module = settings_module()
        api = read("src/api.rs")
        self.assertIn("/v1/me/recommendation", api)
        self.assertIn("fetch_recommendation", module)
        self.assertIn("save_recommendation", module)
        self.assertIn("개인화 추천", module)
        # Only personalization is switched off; 추천순/최신순 remain untouched.
        self.assertIn("관심 분야를 기준으로 이슈 순서와 추천 이유", module)

    def test_load_requests_of_one_run_share_one_ticket(self):
        actions = read("src/screens/settings_actions.rs")
        logic = read("src/screens/settings_logic.rs")
        # One ticket per run, so the three loads of a single run do not invalidate
        # each other while a newer run still supersedes the older one.
        self.assertIn("pub fn next_request", logic)
        self.assertIn("let run = next_request(state.load_epoch);", actions)
        self.assertEqual(actions.count("next_request(state.load_epoch)"), 1)

    def test_setting_writes_are_serialized_on_a_session_owned_slot(self):
        slots = read("src/screens/settings_slots.rs")
        actions = read("src/screens/settings_actions.rs")
        settings = read("src/screens/settings.rs")
        components = read("src/components/settings.rs")
        # One write in flight per setting, owned by ticket, so a second PUT cannot
        # start and the server cannot apply the pair out of order.
        self.assertIn("pub struct WriteSlot", slots)
        self.assertIn("pub fn begin(&mut self) -> Option<u64>", slots)
        self.assertIn("pub fn release(&mut self, ticket: u64)", slots)
        self.assertIn("pub fn reset(&mut self)", slots)
        self.assertIn("state.recommendation_slot.update(|slot|claimed.set(slot.begin()));", unspaced(actions))
        # d554f62 split the nickname save into its own module.
        self.assertIn("state.nickname_slot.update(|slot| claimed.set(slot.begin()));",
                      read("src/screens/settings_nickname.rs"))
        # The UI switch mirrors the same session-owned slot.
        self.assertIn("disabled: state.recommendation_slot.with(|slot| slot.is_in_flight())", settings)
        self.assertIn("disabled=props.disabled", components)

    def test_block_releases_are_owned_per_row_not_by_one_shared_slot(self):
        slots = read("src/screens/settings_slots.rs")
        state = read("src/screens/settings_state.rs")
        actions = read("src/screens/settings_actions.rs")
        settings = read("src/screens/settings.rs")
        # Per-row ownership: a delayed response for one row must not clear another
        # row's pending state — which a single shared Option<i64> could not express.
        self.assertIn("pub struct BlockPendingSet", slots)
        self.assertIn("pub fn begin(&mut self, user_id: i64) -> Option<u64>", slots)
        self.assertIn("pub fn settle(&mut self, user_id: i64, ticket: u64)", slots)
        self.assertIn("state.pending.update(|pending|claimed.set(pending.begin(user.user_id)));", unspaced(actions))
        self.assertIn("state.pending.update(|pending|pending.settle(user.user_id,ticket));", unspaced(actions))
        self.assertIn("disabled=move || state.pending.with(|pending| pending.is_pending(user_id))", settings)
        # No single-slot row indicator remains.
        self.assertNotIn("Option<i64>", state)
        self.assertNotIn("busy", state)

    def test_settings_state_is_shell_owned_for_the_session(self):
        state = read("src/screens/settings_state.rs")
        app = read("src/app.rs")
        settings = read("src/screens/settings.rs")
        # The shell creates the state and owns the session reset; the screen only
        # renders it, so a re-visit cannot start a duplicate write and an in-flight
        # request still lands on the live signals.
        self.assertIn("let settings_state = SettingsState::new(screen, token);", app)
        self.assertIn("settings_state.begin_session();", app)
        self.assertIn("pub fn begin_session(&self)", state)
        self.assertIn("state: SettingsState,", settings)
        # The screen must not own request state: only its local sub-page view.
        for owned in ("recommendation_slot: RwSignal", "nickname_slot: RwSignal", "load_epoch: RwSignal"):
            with self.subTest(field=owned):
                self.assertNotIn(owned, settings)
        self.assertTrue(settings.count("RwSignal::new(") <= 3, "settings.rs must not create request signals")

    def test_logout_request_state_is_shared_and_reset_once_per_session(self):
        logout = read("src/screens/logout.rs")
        app = read("src/app.rs")
        settings = read("src/screens/settings.rs")
        # The shared context owns pending/error/epoch, so a click on either entry
        # point disables both and only one revoke can be in flight.
        self.assertIn("pub pending:", logout)
        self.assertIn("pub error:", logout)
        self.assertIn("pub epoch:", logout)
        self.assertIn("pub fn may_submit_logout", logout)
        self.assertIn("may_submit_logout(pending.get_untracked(), token.get_untracked().is_some())", logout)
        # No per-instance mount effect: it would clear an in-flight revoke's
        # pending/epoch and silently invalidate the request.
        self.assertNotIn("Effect::new", logout)
        # One reset, owned by the shell.
        self.assertIn("logout_context.pending.set(false);", app)
        self.assertIn("logout_context.epoch.update(|epoch| {", app)
        self.assertIn("<Logout screen=state.screen token=state.token context=logout/>", settings)

    def test_loads_are_write_aware_so_a_stale_get_cannot_overwrite_a_settled_put(self):
        slots = read("src/screens/settings_slots.rs")
        state = read("src/screens/settings_state.rs")
        actions = read("src/screens/settings_actions.rs")
        # A load records the revision when it starts and applies only while no
        # write is in flight and none settled since — the case a plain
        # "is a write in flight" check misses, because the write may already have
        # settled by the time the stale GET arrives.
        self.assertIn("pub struct LoadRevision", slots)
        self.assertIn("pub fn admits_load(&self, ticket: u64) -> bool", slots)
        self.assertIn("pub fn block_load_admits(", state)
        self.assertIn("let profile_load = state.nickname_slot.get_untracked().load_ticket();", actions)
        self.assertIn("let recommendation_load = state.recommendation_slot.get_untracked().load_ticket();", actions)
        self.assertIn("!state.nickname_slot.get_untracked().admits_load(profile_load)", unspaced(actions))
        self.assertIn("!state.recommendation_slot.get_untracked().admits_load(recommendation_load)", unspaced(actions))
        self.assertIn("block_load_admits(revision,", actions)
        self.assertIn("state.blocks_revision.update(|revision| revision.settle());", actions)
        # The in-flight-only guard is gone (it admitted a settled write).
        self.assertNotIn(".is_in_flight() { return; }", actions)

    def test_keychain_cleanup_is_scoped_to_the_session_that_logged_out(self):
        logout = read("src/screens/logout.rs")
        app = read("src/app.rs")
        # The cleanup belongs to the session that logged out; a later login is a
        # different generation and must not show this attempt's failure.
        self.assertIn("pub fn cleanup_reports_to_session(owner: u32, current: u32) -> bool", logout)
        self.assertIn("let cleanup_generation = session::advance_generation();", logout)
        self.assertIn("cleanup_reports_to_session(cleanup_generation, session::generation())", logout)
        # A new session clears any stale cleanup notice.
        self.assertIn("logout_context.cleanup_error.set(String::new());", app)

    def test_release_ownership_uses_generation_and_ticket_not_the_token_string(self):
        actions = read("src/screens/settings_actions.rs")
        logic = read("src/screens/settings_logic.rs")
        # A → B → A repeats the token string, so a stale completion must be
        # refused on the monotonic session generation, never on the token alone.
        self.assertIn("pub fn completion_in_session(owner_generation: u32, current_generation: u32) -> bool", logic)
        self.assertIn("let owner_generation = crate::session::generation();", actions)
        self.assertIn("if!completion_in_session(owner_generation,crate::session::generation()){return;}", unspaced(actions))
        # Ownership is (generation, per-row ticket): a stale ticket cannot settle
        # a newer release for the same row.
        self.assertIn("pending.settle(user.user_id, ticket)", actions)

    def test_a_release_settles_the_revision_and_refetches_the_list_either_way(self):
        actions = read("src/screens/settings_actions.rs")
        # The DELETE's server effect is authoritative and unknown on failure, so
        # the earlier list load is invalidated and the list is re-read on both
        # outcomes, while the failure warning is kept.
        self.assertIn("state.blocks_revision.update(|revision| revision.settle());", actions)
        self.assertIn("state.reload.update(|value| *value = value.wrapping_add(1));", actions)
        self.assertIn('Err(message) => state.error.set(message),', actions)
        # The reload must not clear the failure warning.
        self.assertNotIn("state.error.set(String::new());\n    let Some(credential) = credential else", actions)

    def test_nickname_caption_does_not_claim_the_email_is_hidden(self):
        settings = read("src/screens/settings.rs")
        # The caption must not imply that a nickname cannot be the email: it
        # states only that the account email is not exposed automatically.
        self.assertIn("계정 이메일은 자동으로 공개되지 않아요", settings)
        self.assertNotIn("이메일은 공개되지 않아요", settings)

    def test_returning_from_settings_refreshes_the_home_feed(self):
        home_feed = read("src/home_feed.rs")
        # The personalization toggle is not part of the feed request key, so
        # returning from Settings must refetch the feed.
        self.assertIn("pub fn returns_from_preference_screen", home_feed)
        self.assertIn("Screen::Interests | Screen::Settings", home_feed)
        self.assertIn("returned_from_preferences", home_feed)

    def test_block_list_renders_the_server_public_nickname(self):
        settings = read("src/screens/settings.rs")
        # The block row shows the nickname the API now sends (public nickname),
        # never a locally synthesized placeholder.
        self.assertIn("<strong>{user.nickname.clone()}</strong>", settings)
        self.assertNotIn("BLOCK_LIST_NEUTRAL_NICKNAME", settings)

    def test_public_nickname_editor_is_wired_and_never_uses_the_email(self):
        module = settings_module()
        api = read("src/api.rs")
        self.assertIn("/v1/me/profile", api)
        self.assertIn("fetch_profile", module)
        self.assertIn("save_profile", module)
        for source in (module, api):
            self.assertNotIn("nicknameFromEmail", source)
            self.assertNotIn("split('@')", source)

    def test_notices_load_from_the_public_api_route(self):
        # DEC-261123-api-notices-5e1b supersedes the static list of DEC-021.
        settings = read("src/screens/settings.rs")
        notices = read("src/screens/settings_notices.rs")
        self.assertIn('"/v1/notices"', read("src/api.rs"))
        self.assertNotIn("const NOTICES", settings)
        self.assertIn("공지사항이 없어요", notices)
        # Notice text is rendered as a text node, never through an HTML sink.
        self.assertNotIn("inner_html", notices)

    def test_account_view_reuses_the_shared_logout_control(self):
        settings = read("src/screens/settings.rs")
        app = read("src/app.rs")
        self.assertIn("logout: LogoutContext", settings)
        # The context still backs the retained 계정 관리 sub-view, so the server
        # revoke flow and its failure handling stay identical; the MVP no longer
        # renders that sub-view from the main list (D2).
        self.assertIn("let logout_context = LogoutContext {", app)
        self.assertIn("logout=logout_context", app)

    def test_settings_module_files_stay_within_one_responsibility(self):
        for name in SETTINGS_MODULE:
            with self.subTest(file=name):
                lines = read(name).count("\n") + 1
                self.assertLess(lines, 380, f"{name} has {lines} lines")


if __name__ == "__main__":
    unittest.main()
