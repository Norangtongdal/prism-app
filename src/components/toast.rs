//! One shared bottom toast (MVP G).
//!
//! Every transient confirmation — posted, deleted, reported, blocked, saved,
//! correction-requested — renders through this component so the MVP has a
//! single toast surface instead of one bespoke banner per screen.
use leptos::prelude::*;

#[component]
pub fn Toast(open: RwSignal<bool>, message: String) -> impl IntoView {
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
