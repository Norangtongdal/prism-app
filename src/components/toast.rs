//! One shared bottom toast (MVP G).
//!
//! Every transient confirmation — posted, deleted, reported, blocked, saved,
//! correction-requested — renders through this component so the MVP has a
//! single toast surface instead of one bespoke banner per screen. Spec 9-4: a
//! toast shows for 2–3 seconds and then disappears by itself.
use {
  leptos::prelude::*,
  wasm_bindgen::{JsCast, closure::Closure},
};

/// Visible duration for every transient toast. The spec window is 2–3 seconds.
pub const TOAST_VISIBLE_MS: i32 = 2_500;

pub fn toast_visible_ms() -> i32 { TOAST_VISIBLE_MS }

/// Runs `callback` once after `ms` milliseconds on the browser clock.
pub(crate) fn after(ms: i32, callback: impl FnOnce() + 'static) {
  let Some(window) = web_sys::window() else { return };
  let closure = Closure::once_into_js(callback);
  let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(closure.unchecked_ref(), ms);
}

/// Bool-driven toast: opening it starts the dismiss timer. A reopen restarts the
/// timer, and only the newest timer may close it.
#[component]
pub fn Toast(open: RwSignal<bool>, message: String) -> impl IntoView {
  let generation = RwSignal::new(0_u32);
  Effect::new(move |_| {
    if !open.get() {
      return;
    }
    generation.update(|value| *value = value.wrapping_add(1));
    let mine = generation.get_untracked();
    after(toast_visible_ms(), move || {
      if generation.try_get_untracked() == Some(mine) {
        let _ = open.try_set(false);
      }
    });
  });
  view! {
      <Show when=move || open.get()>
          <div class="feedback-banner toast" role="status">
              <span>{message.clone()}</span>
              <button type="button" class="feedback-dismiss" aria-label="닫기"
                  on:click=move |_| open.set(false)>"×"</button>
          </div>
      </Show>
  }
}

/// Clears a string-valued toast after the shared duration. A newer message
/// restarts the timer, so each confirmation stays visible for its full window.
pub fn auto_clear_message(message: RwSignal<String>) {
  let generation = RwSignal::new(0_u32);
  Effect::new(move |_| {
    if message.get().is_empty() {
      return;
    }
    generation.update(|value| *value = value.wrapping_add(1));
    let mine = generation.get_untracked();
    after(toast_visible_ms(), move || {
      if generation.try_get_untracked() == Some(mine) {
        let _ = message.try_set(String::new());
      }
    });
  });
}

#[cfg(test)]
mod tests {
  use super::{TOAST_VISIBLE_MS, toast_visible_ms};

  #[test]
  fn toasts_stay_visible_for_the_two_to_three_second_window() {
    assert_eq!(toast_visible_ms(), TOAST_VISIBLE_MS);
    assert!((2_000..=3_000).contains(&TOAST_VISIBLE_MS));
  }
}
