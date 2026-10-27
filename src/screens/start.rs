//! Final Figma section 01 start screen (`25:2207`).
use crate::{
    components::{ButtonVariant, PrismButton},
    types::Screen,
};
use leptos::prelude::*;

/// IA01 routes to the email account flow or the guest home.
#[component]
pub fn Start(screen: RwSignal<Screen>) -> impl IntoView {
    view! {
        <section class="auth-screen start-screen" aria-labelledby="start-title">
            <header class="start-logo">
                <img src="public/brand/prism-lockup.png" alt="Prism"/>
            </header>
            <div class="start-copy">
                <h1 id="start-title">"오늘의 뉴스를 여러 관점으로,\n내 생각까지 정리해요"</h1>
                <p>"바쁜 하루에도 핵심만 빠르게 확인하고\n다른 생각의 이유까지 살펴보세요"</p>
            </div>
            <footer class="start-actions">
                <PrismButton label="시작하기".to_owned() variant=ButtonVariant::Primary on_click=move |_| screen.set(Screen::Login)/>
                <PrismButton label="둘러보기".to_owned() variant=ButtonVariant::Ghost on_click=move |_| screen.set(Screen::Home)/>
            </footer>
        </section>
    }
}
