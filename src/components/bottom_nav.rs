//! MVP bottom navigation (Figma `8010:156`): two items only, 홈 and 설정.
//!
//! This is the single bottom navigation for every in-app screen. Home renders
//! it inside its shell; the app shell renders it for all other screens. The
//! previous three-item navigation was removed from the MVP (D2) and those
//! screens stay reachable only through the retained code paths.
use {
  crate::types::Screen,
  leptos::prelude::*,
};

/// Navigation routing only; callers plug their own screen signal and guarded
/// navigation callback so the comment draft-leave check keeps working.
#[component]
pub fn BottomNav(screen: RwSignal<Screen>, on_navigate: Callback<Screen>) -> impl IntoView {
  let home_selected = move || screen.get() == Screen::Home;
  let settings_selected = move || screen.get() == Screen::Settings;
  view! {
      <nav class="home-bottom-nav" aria-label="주요 메뉴">
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=home_selected
              aria-current=move || if home_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Home)
          >
              <img src="public/brand/icons/house-filled.svg" alt=""/><span>"피드"</span>
          </button>
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=settings_selected
              aria-current=move || if settings_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Settings)
          >
              <img src="public/brand/icons/settings.svg" alt=""/><span>"설정"</span>
          </button>
      </nav>
  }
}
