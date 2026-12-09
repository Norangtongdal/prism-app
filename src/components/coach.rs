//! One-time coach bubble (demo `coach`): shown once per device key, dismissed by
//! a tap or after five seconds.
use {
  leptos::prelude::*,
  wasm_bindgen::{JsCast, closure::Closure},
};

fn seen(key: &str) -> bool {
  web_sys::window()
    .and_then(|window| window.local_storage().ok().flatten())
    .and_then(|storage| storage.get_item(&format!("prism-tip-{key}")).ok().flatten())
    .is_some_and(|value| value == "1")
}

fn mark_seen(key: &str) {
  if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten()) {
    let _ = storage.set_item(&format!("prism-tip-{key}"), "1");
  }
}

#[component]
pub fn Coach(
  key: &'static str,
  text: &'static str,
  #[prop(optional, into)] class: Option<String>,
  /// "up" puts the demo tip pointer above the bubble; otherwise below.
  #[prop(optional, into)] pointer: Option<String>,
) -> impl IntoView {
  let visible = RwSignal::new(!seen(key));
  Effect::new(move |_| {
    if !visible.get_untracked() {
      return;
    }
    mark_seen(key);
    if let Some(window) = web_sys::window() {
      let callback = Closure::once_into_js(move || {
        visible.try_set(false);
      });
      let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), 5000);
    }
  });
  view! {
      <Show when=move || visible.get()>
          <div class=class.clone().map_or_else(|| "demo-coach".to_owned(), |extra| format!("demo-coach {extra}"))
              role="status" on:click=move |_| visible.set(false)>
              {(pointer.as_deref() == Some("up")).then(|| view! { <img class="demo-coach-pointer" src="public/brand/demo/tip-pointer-up.svg" alt=""/> })}
              <span class="demo-coach-bubble">{text}</span>
              {(pointer.as_deref() != Some("up")).then(|| view! { <img class="demo-coach-pointer" src="public/brand/demo/tip-pointer.svg" alt=""/> })}
          </div>
      </Show>
  }
}
