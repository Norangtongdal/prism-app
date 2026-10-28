//! Figma BottomNav (`9:218`): floating 피드·검색·내 활동·설정 pill.
//!
//! This is the single bottom navigation for every in-app screen. Home renders
//! it inside its shell; the app shell renders it for all other authed screens.
use crate::{core, types::Screen};
use leptos::prelude::*;

/// Navigation routing only; callers plug their own screen signal, session
/// signal, and guarded navigation callback so Comment draft-save checks keep
/// working.
#[component]
pub fn BottomNav(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    on_navigate: Callback<Screen>,
) -> impl IntoView {
    let feed_selected = move || screen.get() == Screen::Home;
    let search_selected = move || screen.get() == Screen::Search;
    let activity_selected = move || {
        matches!(screen.get(), Screen::Saved | Screen::Thoughts | Screen::Comments)
    };
    // Settings is explicitly 준비 중 until section 08 lands; tapping it stays a
    // no-op navigation-wise but announces the state to assistive tech and shows
    // a visible status notice, mirroring the social-login 준비 중 pattern.
    let settings_notice = RwSignal::new(false);
    view! {
        <nav class="home-bottom-nav" aria-label="주요 메뉴">
            <button
                type="button"
                class="home-nav-item"
                class:is-selected=feed_selected
                aria-current=move || if feed_selected() { "page" } else { "false" }
                on:click=move |_| on_navigate.run(Screen::Home)
            >
                <img src="public/brand/icons/house-filled.svg" alt=""/><span>"피드"</span>
            </button>
            <button
                type="button"
                class="home-nav-item"
                class:is-selected=search_selected
                aria-current=move || if search_selected() { "page" } else { "false" }
                on:click=move |_| on_navigate.run(Screen::Search)
            >
                <img src="public/brand/icons/search.svg" alt=""/><span>"검색"</span>
            </button>
            <button
                type="button"
                class="home-nav-item"
                class:is-selected=activity_selected
                aria-current=move || if activity_selected() { "page" } else { "false" }
                on:click=move |_| on_navigate.run(core::require_account(token.get().is_some(), Screen::Saved))
            >
                <img src="public/brand/icons/bookmark.svg" alt=""/><span>"내 활동"</span>
            </button>
            // TODO: Route to Settings when section 08 is in scope.
            <button
                type="button"
                class="home-nav-item"
                aria-disabled="true"
                aria-label="설정 준비 중"
                on:click=move |_| {
                    settings_notice.set(true);
                    set_timeout(move || settings_notice.set(false), std::time::Duration::from_secs(3));
                }
            >
                <img src="public/brand/icons/settings.svg" alt=""/><span>"설정"</span>
            </button>
        </nav>
        {move || settings_notice.get().then(|| view! {
            <p class="home-nav-notice" role="status">"설정은 준비 중입니다"</p>
        })}
    }
}
