//! MVP bottom navigation: 홈 · 내 활동 · 설정. 내 활동 opens the activity area
//! at 저장한 이슈 (re-enabled for the demo alignment) and stays selected on every
//! activity sub-screen (저장한 이슈, 내 댓글, 생각 기록).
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
              aria-label="홈"
              aria-current=move || if home_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Home)
          >
              <img src=move || format!("public/brand/demo/nav/home-{}.svg", if home_selected() { "on" } else { "off" }) alt=""/>{move || home_selected().then(|| view! { <span>"홈"</span> })}
          </button>
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=activity_selected
              aria-label="내 활동"
              aria-current=move || if activity_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Saved)
          >
              <img src=move || format!("public/brand/demo/nav/activity-{}.svg", if activity_selected() { "on" } else { "off" }) alt=""/>{move || activity_selected().then(|| view! { <span>"내 활동"</span> })}
          </button>
          <button
              type="button"
              class="home-nav-item"
              class:is-selected=settings_selected
              aria-label="설정"
              aria-current=move || if settings_selected() { "page" } else { "false" }
              on:click=move |_| on_navigate.run(Screen::Settings)
          >
              <img src=move || format!("public/brand/demo/nav/settings-{}.svg", if settings_selected() { "on" } else { "off" }) alt=""/>{move || settings_selected().then(|| view! { <span>"설정"</span> })}
          </button>
      </nav>
  }
}
