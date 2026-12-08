//! MVP bottom navigation: 피드 · 내 활동 · 설정. 내 활동 opens the activity area
//! at 내 댓글 (저장한 이슈 is off since 2026-12-08, so it is no longer a nav
//! destination) and stays selected on every activity sub-screen (내 댓글,
//! 생각 기록).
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
  let activity_selected = move || matches!(screen.get(), Screen::Saved | Screen::ActivityComments | Screen::Thoughts);
  view! {
      <nav class="home-bottom-nav" aria-label="주요 메뉴">
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=home_selected
              aria-label="피드"
              aria-current=move || if home_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Home)
          >
              <img src="public/brand/icons/house-filled.svg" alt=""/><span>"피드"</span>
          </button>
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=activity_selected
              aria-label="내 활동"
              aria-current=move || if activity_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::ActivityComments)
          >
              <img src="public/brand/icons/notebook-pen.svg" alt=""/><span>"내 활동"</span>
          </button>
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=settings_selected
              aria-label="설정"
              aria-current=move || if settings_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Settings)
          >
              <img src="public/brand/icons/settings.svg" alt=""/><span>"설정"</span>
          </button>
      </nav>
  }
}
