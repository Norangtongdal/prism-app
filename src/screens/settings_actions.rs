//! Settings requests: the session-scoped loads and the block-list,
//! recommendation-preference and nickname mutations. The write slots live in
//! the shell-owned [`SettingsState`], so a request that is in flight while the
//! screen unmounts still lands on the live signals and a second visit cannot
//! start a duplicate write for the same account.
use {
  super::{
    settings_logic::{
      NICKNAME_MAX, NICKNAME_MIN, completion_in_session, current_request, next_request, nickname_candidate, remove_blocked,
    },
    settings_state::{SettingsState, block_load_admits},
  },
  crate::{
    api,
    records::Load,
    types::{BlockedUser, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
};

/// What a settled serialized write applies: the value the control must show, or
/// `None` when a newer request or session superseded this one (the newer owner
/// owns the value). Because writes are serialized, on a clean failure
/// `previous` is still the value the server holds, so the rollback restores
/// exactly that.
pub fn settled_value(still_current: bool, confirmed: Option<bool>, previous: bool) -> Option<bool> {
  if !still_current {
    return None;
  }
  Some(confirmed.unwrap_or(previous))
}

/// Load the block list, the public nickname and the personalization preference.
/// One ticket covers the whole run, so the three requests of a single run do
/// not invalidate each other. Each load also records its setting's write
/// revision, so a GET issued before a PUT can never overwrite the value that
/// PUT stored. The run is re-issued whenever the screen asks to reload (a
/// settled release).
pub fn connect(state: SettingsState) {
  Effect::new(move |_| {
    let _ = state.reload.get();
    let credential = state.token.get();
    let run = next_request(state.load_epoch);
    let blocks_load = state.blocks_revision.get_untracked().ticket();
    let profile_load = state.nickname_slot.get_untracked().load_ticket();
    let recommendation_load = state.recommendation_slot.get_untracked().load_ticket();

    let Some(credential) = credential else {
      state.blocks.set(Load::Ready(Vec::new()));
      state.profile.set(Load::Ready(String::new()));
      state.nickname_input.set(String::new());
      state.personalization.set(Load::Ready(true));
      return;
    };

    // Keep a settled value on screen while it is re-read; a skeleton only
    // appears when there is nothing valid to show yet (first load or session
    // change), and never replaces an in-flight write's optimistic value.
    if !state.pending.get_untracked().any() && !matches!(state.blocks.get_untracked(), Load::Ready(_)) {
      state.blocks.set(Load::Loading);
    }
    if !state.nickname_slot.get_untracked().is_in_flight() && !matches!(state.profile.get_untracked(), Load::Ready(_)) {
      state.profile.set(Load::Loading);
    }
    if !state.recommendation_slot.get_untracked().is_in_flight()
      && !matches!(state.personalization.get_untracked(), Load::Ready(_))
    {
      state.personalization.set(Load::Loading);
    }

    let blocks_credential = credential.clone();
    spawn_local(async move {
      let result = api::fetch_blocked_users(&blocks_credential).await;
      if !current_request(
        run,
        state.load_epoch.get_untracked(),
        state.token.get_untracked().as_deref(),
        &blocks_credential,
      ) {
        return;
      }
      // A row release that settled while this load was in flight invalidates
      // it.
      let revision = state.blocks_revision.get_untracked();
      if !block_load_admits(revision, state.pending.get_untracked().any(), blocks_load) {
        return;
      }
      state.blocks.set(
        result
          .map(|items| items.items)
          .map_or_else(Load::Failed, Load::Ready),
      );
    });

    let profile_credential = credential.clone();
    spawn_local(async move {
      let result = api::fetch_profile(&profile_credential).await;
      if !current_request(
        run,
        state.load_epoch.get_untracked(),
        state.token.get_untracked().as_deref(),
        &profile_credential,
      ) {
        return;
      }
      // A write that settled while this load was in flight owns the value.
      if !state
        .nickname_slot
        .get_untracked()
        .admits_load(profile_load)
      {
        return;
      }
      match result {
        Ok(data) => {
          state.nickname_input.set(data.nickname.clone());
          state.profile.set(Load::Ready(data.nickname));
        },
        Err(message) => state.profile.set(Load::Failed(message)),
      }
    });

    let recommendation_credential = credential;
    spawn_local(async move {
      let result = api::fetch_recommendation(&recommendation_credential).await;
      if !current_request(
        run,
        state.load_epoch.get_untracked(),
        state.token.get_untracked().as_deref(),
        &recommendation_credential,
      ) {
        return;
      }
      if !state
        .recommendation_slot
        .get_untracked()
        .admits_load(recommendation_load)
      {
        return;
      }
      state.personalization.set(
        result
          .map(|data| data.personalization)
          .map_or_else(Load::Failed, Load::Ready),
      );
    });
  });
}

/// Release one block. Ownership is (session generation, per-row request
/// ticket): a delayed response for one row never clears another row's pending
/// state, and a stale completion — including one from a previous session whose
/// token value repeats (A → B → A) — never clears a newer release. The DELETE's
/// effect on the server is the authority, and a failure leaves it unknown, so
/// the earlier list load is invalidated and the list is re-read either way
/// while the failure warning is kept.
pub fn unblock(state: SettingsState, user: BlockedUser) {
  let Some(credential) = state.token.get_untracked() else {
    state.screen.set(Screen::Login);
    return;
  };
  // The session generation is monotonic, so this owner id can never recur.
  let owner_generation = crate::session::generation();
  let claimed = std::cell::Cell::new(None);
  state
    .pending
    .update(|pending| claimed.set(pending.begin(user.user_id)));
  let Some(ticket) = claimed.get() else {
    return;
  };
  state.error.set(String::new());
  spawn_local(async move {
    let result = api::unblock_user(user.user_id, &credential).await;
    // Ignore a completion from a previous session, on the generation — never on
    // the token string, which can repeat.
    if !completion_in_session(owner_generation, crate::session::generation()) {
      return;
    }
    // Settle only this row's own ticket, so a concurrent release of another row
    // keeps its pending state and indicator.
    state
      .pending
      .update(|pending| pending.settle(user.user_id, ticket));
    // Invalidate any list load that started before this settle, then re-read
    // the list authoritatively: a failed DELETE may still have been applied.
    state.blocks_revision.update(|revision| revision.settle());
    match result {
      Ok(()) => {
        state.blocks.update(|current| {
          if let Load::Ready(items) = current {
            remove_blocked(items, user.user_id);
          }
        });
        state.toast.set("차단을 해제했어요".into());
      },
      Err(message) => state.error.set(message),
    }
    state.reload.update(|value| *value = value.wrapping_add(1));
  });
}

/// Persist the personalization preference. The slot is session-owned, so a
/// second PUT is refused while one is in flight — leaving and re-entering the
/// screen cannot start a duplicate — and only this request's own ticket may
/// release the slot.
pub fn set_personalization(state: SettingsState, next: bool) {
  let claimed = std::cell::Cell::new(None);
  state
    .recommendation_slot
    .update(|slot| claimed.set(slot.begin()));
  let Some(ticket) = claimed.get() else {
    return;
  };
  let Some(credential) = state.token.get_untracked() else {
    state
      .recommendation_slot
      .update(|slot| slot.release(ticket));
    state.screen.set(Screen::Login);
    return;
  };
  let previous = matches!(state.personalization.get_untracked(), Load::Ready(true));
  state.error.set(String::new());
  // Optimistic: the switch reflects the intent immediately.
  state.personalization.set(Load::Ready(next));
  spawn_local(async move {
    let result = api::save_recommendation(next, &credential).await;
    let owns = state.token.get_untracked().as_deref() == Some(credential.as_str())
      && state.recommendation_slot.get_untracked().owns(ticket);
    // Release only while this request still owns the slot: a previous session's
    // completion must not free the new session's slot.
    if owns {
      state
        .recommendation_slot
        .update(|slot| slot.release(ticket));
    }
    let confirmed = result.as_ref().ok().map(|data| data.personalization);
    if let Some(value) = settled_value(owns, confirmed, previous) {
      state.personalization.set(Load::Ready(value));
    }
    if owns {
      if let Err(message) = result {
        state.error.set(message);
      }
    }
  });
}

/// Save the public nickname. The client trims and bounds the value first, and
/// the server re-validates. Slot ownership matches the toggle, so a previous
/// session's completion cannot release the new session's slot.
pub fn save_nickname(state: SettingsState) {
  let claimed = std::cell::Cell::new(None);
  state.nickname_slot.update(|slot| claimed.set(slot.begin()));
  let Some(ticket) = claimed.get() else {
    return;
  };
  let Some(credential) = state.token.get_untracked() else {
    state.nickname_slot.update(|slot| slot.release(ticket));
    state.error.set("지금은 닉네임을 저장할 수 없어요. 잠시 뒤 다시 시도해 주세요.".into());
    return;
  };
  let Some(candidate) = nickname_candidate(&state.nickname_input.get_untracked()) else {
    state.nickname_slot.update(|slot| slot.release(ticket));
    state.error.set(format!(
      "닉네임은 앞뒤 공백을 빼고 {NICKNAME_MIN}~{NICKNAME_MAX}자로 입력해 주세요."
    ));
    return;
  };
  state.error.set(String::new());
  spawn_local(async move {
    let result = api::save_profile(&candidate, &credential).await;
    let owns = state.token.get_untracked().as_deref() == Some(credential.as_str())
      && state.nickname_slot.get_untracked().owns(ticket);
    if owns {
      state.nickname_slot.update(|slot| slot.release(ticket));
    }
    if !owns {
      return;
    }
    match result {
      Ok(data) => {
        state.nickname_input.set(data.nickname.clone());
        state.profile.set(Load::Ready(data.nickname));
        state.toast.set("닉네임을 저장했어요".into());
      },
      Err(message) => state.error.set(message),
    }
  });
}

#[cfg(test)]
mod tests {
  use super::settled_value;

  #[test]
  fn a_settled_write_confirms_or_rolls_back_the_last_choice() {
    // Success: the server's confirmed value wins.
    assert_eq!(settled_value(true, Some(false), true), Some(false));
    // Failure: the rollback restores the pre-write value. Writes are
    // serialized, so nothing else changed the server value in the meantime.
    assert_eq!(settled_value(true, None, true), Some(true));
    assert_eq!(settled_value(true, None, false), Some(false));
    // A superseded request (or session) owns nothing and must not touch the
    // value.
    assert_eq!(settled_value(false, Some(false), true), None);
    assert_eq!(settled_value(false, None, true), None);
  }
}
