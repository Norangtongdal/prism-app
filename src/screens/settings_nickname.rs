//! Public nickname save for Settings 8-6 (MVP). Lives beside the other
//! Settings requests; the write slot and the nickname signals are shell-owned
//! by [`SettingsState`] (DEC-020), and the bounds are the shared 2–12 contract.
use {
  super::{
    settings_logic::{NICKNAME_MAX, NICKNAME_MIN, nickname_candidate},
    settings_state::SettingsState,
    sheets::SheetShell,
    states::InlineAlert,
  },
  crate::{api, records::Load},
  leptos::{prelude::*, task::spawn_local},
};

/// The 8-6 nickname sheet: prefilled input, inline error and 저장. It lives with
/// the save request so the Settings screen file keeps one responsibility.
pub fn nickname_sheet(state: SettingsState, shared_nickname: RwSignal<Option<String>>) -> impl IntoView {
  view! {
    <Show when=move || state.nickname_sheet.get()>
      <SheetShell
        open=Signal::derive(move || state.nickname_sheet.get())
        on_close=Callback::new(move |()| state.nickname_sheet.set(false))
        title="닉네임 수정"
        overlay_class="settings-sheet-overlay"
        section_class="settings-sheet">
        <label class="settings-field">
          <span class="settings-label">"공개 닉네임"</span>
          <input class="settings-nickname-input" type="text" maxlength=format!("{NICKNAME_MAX}")
            autocomplete="nickname" aria-label="공개 닉네임"
            prop:value=move || state.nickname_input.get()
            on:input=move |event| { state.nickname_input.set(event_target_value(&event)); state.error.set(String::new()); }/>
          <span class="settings-description">{format!("{NICKNAME_MIN}~{NICKNAME_MAX}자로 입력해 주세요. 이미 남긴 댓글은 이전 닉네임 그대로 보여요.")}</span>
        </label>
        {move || if state.error.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <InlineAlert message=state.error.get()/> }.into_any() }}
        <button type="button" class="prism-button prism-button--primary"
          disabled=move || nickname_candidate(&state.nickname_input.get()).is_none()
          on:click=move |_| save_nickname(state, shared_nickname)>"저장"</button>
      </SheetShell>
    </Show>
  }
}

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
