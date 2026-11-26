//! Public nickname save for Settings 8-6 (MVP). Lives beside the other
//! Settings requests; the write slot and the nickname signals are shell-owned
//! by [`SettingsState`] (DEC-020), and the bounds are the shared 2–10 contract.
use {
  super::{
    settings_logic::{NICKNAME_MAX, NICKNAME_MIN, nickname_candidate},
    settings_state::SettingsState,
  },
  crate::{api, records::Load},
  leptos::{prelude::*, task::spawn_local},
};

/// Save the public nickname. The client trims and bounds the value first, and
/// the server re-validates. Slot ownership matches the toggle, so a previous
/// session's completion cannot release the new session's slot.
pub fn save_nickname(state: SettingsState, shared_nickname: RwSignal<Option<String>>) {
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
        state.profile.set(Load::Ready(data.nickname.clone()));
        shared_nickname.set(Some(data.nickname));
        state.nickname_sheet.set(false);
        state.toast.set("닉네임을 저장했어요".into());
      },
      // The sheet stays open so the error shows under its input (spec 8-6).
      Err(message) => state.error.set(message),
    }
  });
}
