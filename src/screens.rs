//! Screen layer: Leptos views and boundary interaction, no domain ownership.
mod account;
pub mod interests;
mod auth;
pub mod start;
mod account_data;
pub mod briefing;
pub mod explore;
mod explore_logic;
pub mod home;
mod interests_logic;
pub mod issues;
pub mod logout;
pub mod onboarding;
pub mod saved;
pub mod states;
mod summaries;
pub mod terms;

use {crate::types::Screen, leptos::prelude::*};
pub use {
    auth::Account,
    interests::Interests,
    briefing::Briefing,
    explore::Explore,
    home::Home,
    issues::Issues,
    logout::{Logout, LogoutContext},
    onboarding::{Onboarding, Splash},
    saved::Saved,
    start::Start,
    terms::Terms,
};

/// Clearly labeled research-only screens without a live service.
#[component]
pub fn Mock(screen: RwSignal<Screen>, title: &'static str) -> impl IntoView {
    view! { <section class="page">
        <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 홈으로"</button>
        <h1>{title}</h1>
        <p class="state">"연구용 화면입니다. 실제 알림이나 보상은 제공되지 않습니다."</p>
    </section> }
}
