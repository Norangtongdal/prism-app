//! Session-owned Settings state. The shell creates one instance so a write
//! slot, a per-row pending set and the loaded values outlive any single visit
//! to the Settings screen: a request still in flight while the screen unmounts
//! lands on the live signals, and a second visit cannot start a duplicate
//! write. The ownership primitives live in `settings_slots` and are unit-tested
//! there.
use {
  super::settings_slots::{BlockPendingSet, LoadRevision, WriteSlot},
  crate::{
    records::Load,
    types::{BlockedUser, Screen},
  },
  leptos::prelude::*,
};

/// The Settings signals the shell owns for the whole session.
#[derive(Clone, Copy)]
pub struct SettingsState {
  pub screen:              RwSignal<Screen>,
  pub token:               RwSignal<Option<String>>,
  pub blocks:              RwSignal<Load<Vec<BlockedUser>>>,
  pub blocks_revision:     RwSignal<LoadRevision>,
  pub pending:             RwSignal<BlockPendingSet>,
  pub error:               RwSignal<String>,
  pub toast:               RwSignal<String>,
  pub personalization:     RwSignal<Load<bool>>,
  pub recommendation_slot: RwSignal<WriteSlot>,
  pub profile:             RwSignal<Load<String>>,
  pub nickname_input:      RwSignal<String>,
  pub nickname_slot:       RwSignal<WriteSlot>,
  pub load_epoch:          RwSignal<u64>,
  /// Bumped to re-fetch the three values. A release bumps it after settling so
  /// the list is re-read authoritatively instead of trusting the local edit.
  pub reload:              RwSignal<u32>,
  /// Latest published app version from `GET /v1/app/version` (Settings 8-14).
  /// `None` until loaded or when the fetch fails: the row shows the current version only.
  pub latest_version:      RwSignal<Option<String>>,
  /// Open state of the 8-6 nickname sheet shown over Settings.
  pub nickname_sheet:      RwSignal<bool>,
  /// Published notices from `GET /v1/notices` (DEC-261123-api-notices-5e1b).
  /// Shell-owned like the other settings reads, so an in-flight load lands here.
  pub notices:             RwSignal<Load<Vec<crate::types::Notice>>>,
}

impl SettingsState {
  pub fn new(screen: RwSignal<Screen>, token: RwSignal<Option<String>>) -> Self {
    Self {
      screen,
      token,
      blocks: RwSignal::new(Load::Loading),
      notices: RwSignal::new(Load::Loading),
      blocks_revision: RwSignal::new(LoadRevision::default()),
      pending: RwSignal::new(BlockPendingSet::default()),
      error: RwSignal::new(String::new()),
      toast: RwSignal::new(String::new()),
      personalization: RwSignal::new(Load::Loading),
      recommendation_slot: RwSignal::new(WriteSlot::default()),
      profile: RwSignal::new({
        // Debug fixture: the Settings frame shows the sample nickname. Guarded to
        // wasm because `frame_from_query` touches `web_sys::window`, which panics
        // in native unit tests.
        #[cfg(all(debug_assertions, target_arch = "wasm32"))]
        {
          if matches!(crate::debug::frame_from_query(), Some(crate::debug::DebugFrame::Settings | crate::debug::DebugFrame::SettingsNicknameSheet)) {
            Load::Ready("나연".to_owned())
          } else {
            Load::Loading
          }
        }
        #[cfg(not(all(debug_assertions, target_arch = "wasm32")))]
        {
          Load::Loading
        }
      }),
      nickname_input: RwSignal::new({
        // Debug fixture: the 8-6 sheet shows the sample nickname as its current value.
        #[cfg(all(debug_assertions, target_arch = "wasm32"))]
        {
          if matches!(crate::debug::frame_from_query(), Some(crate::debug::DebugFrame::SettingsNicknameSheet)) {
            "나연".to_owned()
          } else {
            String::new()
          }
        }
        #[cfg(not(all(debug_assertions, target_arch = "wasm32")))]
        {
          String::new()
        }
      }),
      nickname_slot: RwSignal::new(WriteSlot::default()),
      load_epoch: RwSignal::new(0),
      reload: RwSignal::new(0),
      latest_version: RwSignal::new(None),
      nickname_sheet: RwSignal::new({
        #[cfg(all(debug_assertions, target_arch = "wasm32"))]
        {
          matches!(crate::debug::frame_from_query(), Some(crate::debug::DebugFrame::SettingsNicknameSheet))
        }
        #[cfg(not(all(debug_assertions, target_arch = "wasm32")))]
        {
          false
        }
      }),
    }
  }

  /// A session change: free both write slots, drop every in-flight row release
  /// and clear the previous account's loaded values so they are never shown for
  /// the next session. A prior session's late completion releases nothing here.
  pub fn begin_session(&self) {
    self.recommendation_slot.update(|slot| slot.reset());
    self.nickname_slot.update(|slot| slot.reset());
    self.blocks_revision.update(|revision| revision.settle());
    self.pending.update(|pending| pending.clear());
    self.blocks.set(Load::Loading);
    self.personalization.set(Load::Loading);
    self.profile.set(Load::Loading);
    self.nickname_input.set(String::new());
    self.error.set(String::new());
    self.toast.set(String::new());
  }
}

/// Whether a block-list load holding `ticket` may apply: no row release in
/// flight and none settled since the load started. Unblocking is per-row, so
/// the block list uses a plain revision instead of a write slot.
pub fn block_load_admits(revision: LoadRevision, release_in_flight: bool, ticket: u64) -> bool {
  !release_in_flight && revision.admits(ticket)
}

#[cfg(test)]
mod tests {
  use {
    super::{SettingsState, block_load_admits},
    crate::{screens::settings_slots::LoadRevision, types::Screen},
    leptos::prelude::{GetUntracked, RwSignal, Update},
  };

  #[test]
  fn a_block_list_load_is_refused_while_a_release_is_pending_or_settled() {
    let mut revision = LoadRevision::default();
    let load = revision.ticket();
    assert!(block_load_admits(revision, false, load));
    // A row release in flight owns the list.
    assert!(!block_load_admits(revision, true, load));
    // A release that settled while the load was in flight invalidates it.
    revision.settle();
    assert!(!block_load_admits(revision, false, load));
    // A load started after the settle may apply.
    assert!(block_load_admits(revision, false, revision.ticket()));
  }

  #[test]
  fn a_mid_flight_reload_is_refused_for_a_pending_and_a_settled_row() {
    let state = SettingsState::new(
      RwSignal::new(Screen::Settings),
      RwSignal::new(Some("account-a".to_owned())),
    );
    let load = state.blocks_revision.get_untracked().ticket();
    assert!(block_load_admits(
      state.blocks_revision.get_untracked(),
      state.pending.get_untracked().any(),
      load
    ));
    // A reload starts, then row 5's release begins and settles: the reload must
    // not resurrect the row on either side of the settle.
    let claimed = std::cell::Cell::new(None);
    state
      .pending
      .update(|pending| claimed.set(pending.begin(5)));
    let ticket = claimed.get().expect("row 5 claims a ticket");
    assert!(!block_load_admits(
      state.blocks_revision.get_untracked(),
      state.pending.get_untracked().any(),
      load
    ));
    state.pending.update(|pending| pending.settle(5, ticket));
    state.blocks_revision.update(|revision| revision.settle());
    assert!(!block_load_admits(
      state.blocks_revision.get_untracked(),
      state.pending.get_untracked().any(),
      load
    ));
    // A reload started after the release settled may apply.
    let fresh = state.blocks_revision.get_untracked().ticket();
    assert!(block_load_admits(
      state.blocks_revision.get_untracked(),
      state.pending.get_untracked().any(),
      fresh
    ));
  }

  #[test]
  fn a_failed_release_still_invalidates_an_earlier_list_load() {
    // A DELETE that fails leaves the server effect unknown, so the list must be
    // re-read: the earlier load is invalidated exactly as on success.
    let state = SettingsState::new(
      RwSignal::new(Screen::Settings),
      RwSignal::new(Some("account-a".to_owned())),
    );
    let load = state.blocks_revision.get_untracked().ticket();
    let claimed = std::cell::Cell::new(None);
    state
      .pending
      .update(|pending| claimed.set(pending.begin(6)));
    let ticket = claimed.get().expect("row 6 claims a ticket");
    // The failure path settles the row and the revision, then re-fetches.
    state.pending.update(|pending| pending.settle(6, ticket));
    state.blocks_revision.update(|revision| revision.settle());
    assert!(!block_load_admits(
      state.blocks_revision.get_untracked(),
      state.pending.get_untracked().any(),
      load
    ));
    let refetched = state.blocks_revision.get_untracked().ticket();
    assert!(block_load_admits(
      state.blocks_revision.get_untracked(),
      state.pending.get_untracked().any(),
      refetched
    ));
  }

  #[test]
  fn a_session_change_frees_the_shell_owned_slots_revisions_and_rows() {
    let state = SettingsState::new(
      RwSignal::new(Screen::Settings),
      RwSignal::new(Some("account-a".to_owned())),
    );
    let claimed = std::cell::Cell::new(None);
    state
      .recommendation_slot
      .update(|slot| claimed.set(slot.begin()));
    let load = state.recommendation_slot.get_untracked().load_ticket();
    let row = std::cell::Cell::new(None);
    state.pending.update(|pending| row.set(pending.begin(9)));
    assert!(claimed.get().is_some());
    assert!(row.get().is_some());
    state.begin_session();
    assert!(!state.recommendation_slot.get_untracked().is_in_flight());
    assert!(!state.nickname_slot.get_untracked().is_in_flight());
    assert!(!state.recommendation_slot.get_untracked().admits_load(load));
    assert!(!state.pending.get_untracked().any());
  }
}
