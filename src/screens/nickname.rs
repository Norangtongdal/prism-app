//! MVP nickname entry (Figma `8010:101` MVP·닉네임 입력).
//!
//! The app has no login: the nickname plus a device-scoped anonymous account is
//! the whole identity. Submitting validates 2–10 code points, ensures a device
//! id, issues the anonymous token, and hands off to the consent screen.
use {
  crate::{api, core, session, types::Screen},
  leptos::{prelude::*, task::spawn_local},
};

#[component]
pub fn Nickname(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  /// The shell's nickname signal: the home greeting reads it, so a new name shows
  /// on the first home visit (spec 1-7 · QA A-16) instead of after a relaunch.
  nickname_signal: RwSignal<Option<String>>,
) -> impl IntoView {
  #[cfg(debug_assertions)]
  let seeded = matches!(
    crate::debug::frame_from_query(),
    Some(crate::debug::DebugFrame::Nickname)
  );
  #[cfg(not(debug_assertions))]
  let seeded = false;
  // Returning from the consent step keeps the name already entered (spec 1-7 · QA A-17).
  let value = RwSignal::new(if seeded {
    "나연".to_owned()
  } else {
    session::stored_nickname().unwrap_or_default()
  });
  let pending = RwSignal::new(false);
  let error = RwSignal::new(String::new());
  let suggestions = RwSignal::new(Vec::<String>::new());
  let valid = move || core::valid_nickname(&value.get()).is_some();
  // The name the server rejected as taken. Submitting stays blocked until the
  // value changes (spec 1-3: the error sits under the input and progress is held).
  let rejected = RwSignal::new(None::<String>);
  let submit = move |_| {
    if pending.get_untracked() {
      return;
    }
    let Some(nickname) = core::valid_nickname(&value.get_untracked()).map(str::to_owned) else {
      return;
    };
    pending.set(true);
    error.set(String::new());
    suggestions.set(Vec::new());
    spawn_local(async move {
      // Demo: check availability first so a taken nickname can offer three
      // alternatives before any session is issued.
      match api::check_nickname(&nickname).await {
        Ok(check) if !check.available => {
          error.set(if check.error.is_empty() { api::NICKNAME_TAKEN_MESSAGE.into() } else { check.error });
          suggestions.set(check.suggestions);
          pending.set(false);
          return;
        },
        Ok(_) => {},
        Err(_) => {},
      }
      let device_id = match session::load_device_id().await {
        Ok(Some(id)) => id,
        Ok(None) => {
          let Some(id) = session::generate_device_id() else {
            error.set("기기 정보를 준비하지 못했습니다. 다시 시도해 주세요.".into());
            pending.set(false);
            return;
          };
          if let Err(message) = session::store_device_id(&id).await {
            leptos::logging::warn!("device id store failed: {message}");
          }
          id
        },
        Err(message) => {
          error.set(message);
          pending.set(false);
          return;
        },
      };
      match api::anonymous_login(&device_id, &nickname).await {
        Ok(new_token) => {
          if !session::store_nickname(&nickname) {
            leptos::logging::warn!("nickname could not be persisted");
          }
          nickname_signal.set(Some(nickname.clone()));
          if let Err(message) = session::store(&new_token).await {
            // The session still works for this run; it is re-issued on relaunch.
            leptos::logging::warn!("session store failed: {message}");
          } else {
            session::advance_generation();
          }
          token.set(Some(new_token));
          pending.set(false);
          screen.set(Screen::Terms);
        },
        Err(message) => {
          if message == api::NICKNAME_TAKEN_MESSAGE {
            rejected.set(Some(nickname.clone()));
          }
          error.set(message);
          pending.set(false);
        },
      }
    });
  };
  view! {
      <section class="auth-screen nickname-screen" aria-labelledby="nickname-title">
          // Figma 8010:101: 상단은 뒤로가기 없이 Prism 락업 로고(8px 20px, 48px).
          <header class="nickname-topbar">
              <crate::components::brand::PrismLogo class="nickname-logo".to_owned()/>
          </header>
          <main class="nickname-body">
              <img class="nickname-character" src="public/brand/demo/ob/char-wave.webp" alt=""/>
              <h1 id="nickname-title">"Prism에서 쓸"<br/>"닉네임을 정해 주세요"</h1>
              <p class="nickname-description">"로그인 없이 닉네임만으로 참여해요"<br/>"댓글과 의견 지도에 이 이름이 보여요"</p>
              <div class="nickname-field">
                  <label>
                      <span class="visually-hidden">"닉네임"</span>
                      <input type="text" inputmode="text" autocomplete="nickname" maxlength="12"
                          placeholder="닉네임 (2~12자)"
                          prop:value=move || value.get()
                          on:input=move |ev| {
                              value.set(event_target_value(&ev));
                              error.set(String::new());
                          }/>
                  </label>
                  <p class="nickname-count">{move || format!("2~12자 · {}/12", value.get().trim().chars().count())}</p>
              </div>
              <Show when=move || !error.get().is_empty()>
                  <p class="form-error" role="alert">{move || error.get()}</p>
              </Show>
              <Show when=move || !suggestions.get().is_empty()>
                  <div class="nickname-suggestions" role="group" aria-label="추천 닉네임">
                      <p class="nickname-suggestion-label">"이런 닉네임은 어때요?"</p>
                      <div class="nickname-suggestion-chips">
                          {move || suggestions.get().into_iter().map(|suggestion| {
                              let pick = suggestion.clone();
                              view! { <button type="button" class="thought-chip"
                                  on:click=move |_| {
                                      value.set(pick.clone());
                                      error.set(String::new());
                                      suggestions.set(Vec::new());
                                  }>{suggestion}</button> }
                          }).collect_view()}
                      </div>
                  </div>
              </Show>
          </main>
          <footer class="nickname-actions">
              <button type="button" class="prism-button prism-button--primary"
                  disabled=move || !valid() || pending.get() || core::nickname_rejected(&value.get(), rejected.get().as_deref())
                  on:click=submit>
                  {move || if pending.get() { "확인 중…" } else { "시작하기" }}
              </button>
          </footer>
      </section>
  }
}
