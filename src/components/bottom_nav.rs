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
    let settings_selected = move || screen.get() == Screen::Settings;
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
