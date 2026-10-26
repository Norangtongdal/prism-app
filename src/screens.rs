//! Screen layer: Leptos views and boundary interaction, no domain ownership.
pub mod account;
pub mod briefing;
pub mod explore;
pub mod home;
pub mod logout;
pub mod onboarding;
pub mod saved;
pub mod states;

pub use account::{Account, Interests, Terms};
pub use briefing::Briefing;
pub use explore::Explore;
pub use home::Home;
pub use logout::{Logout, LogoutContext};
pub use onboarding::{Onboarding, Splash};
pub use saved::Saved;

use crate::types::Screen;
use leptos::prelude::*;

/// Clearly labeled research-only screens without a live service.
#[component]
pub fn Mock(screen: RwSignal<Screen>, title: &'static str) -> impl IntoView {
    view! { <section class="page">
        <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 홈으로"</button>
        <h1>{title}</h1>
        <p class="state">"연구용 화면입니다. 실제 알림이나 보상은 제공되지 않습니다."</p>
    </section> }
}
