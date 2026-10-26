//! Entry composition for the Prism screen flows.
use crate::records::Records;
use crate::screens::*;
use crate::{
    api, core,
    types::{Article, Items, Screen},
};
use leptos::{prelude::*, task::spawn_local};
use wasm_bindgen::{closure::Closure, JsCast};

#[component]
pub fn App() -> impl IntoView {
    let onboarded_marker = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(onboarding::ONBOARDED_KEY).ok().flatten());
    let onboarded = core::onboarding_complete(onboarded_marker.as_deref());
    let screen = RwSignal::new(Screen::Splash);
    let token = RwSignal::new(None::<String>);
    let articles = RwSignal::new(Vec::<Article>::new());
    let selected = RwSignal::new(None::<Article>);
    let category = RwSignal::new(String::new());
    let query = RwSignal::new(String::new());
    let recent = RwSignal::new(Vec::<String>::new());
    let sort = RwSignal::new(String::from("newest"));
    let loading = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let refresh = RwSignal::new(0_u32);
    let request_epoch = RwSignal::new(core::RequestEpoch::default());

    let destination = core::initial_screen(onboarded, token.get_untracked().is_some());
    if let Some(window) = web_sys::window() {
        let callback = Closure::once(move || screen.set(destination));
        if window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                1200,
            )
            .is_ok()
        {
            callback.forget();
        } else {
            screen.set(destination);
        }
    } else {
        screen.set(destination);
    }

    Effect::new(move |_| {
        let page = screen.get();
        let filter = category.get();
        let search = query.get();
        let order = sort.get();
        let _generation = refresh.get();
        request_epoch.update(|epoch| {
            epoch.next();
        });
        let generation = request_epoch.get_untracked().current();
        if !matches!(page, Screen::Home | Screen::Search)
            || (page == Screen::Search && search.is_empty() && filter.is_empty())
        {
            loading.set(false);
            return;
        }
        loading.set(true);
        error.set(String::new());
        let path = format!(
            "/v1/articles?category={}&q={}&sort={}",
            js_sys::encode_uri_component(&filter),
            js_sys::encode_uri_component(&search),
            order
        );
        spawn_local(async move {
            let result = api::request::<Items<Article>>("GET", &path, None, None::<&()>).await;
            if !request_epoch.get_untracked().accepts(generation) {
                return;
            }
            match result {
                Ok(data) => articles.set(data.items),
                Err(message) => {
                    articles.set(Vec::new());
                    error.set(message);
                }
            }
            loading.set(false);
        });
    });

    view! {
        <main class=move || if matches!(screen.get(), Screen::Splash | Screen::Onboarding(_)) {
            "container immersive"
        } else { "container" }>
            <Show when=move || !matches!(screen.get(), Screen::Splash | Screen::Onboarding(_))>
                <header class="brand"><img src="public/brand/prism-lockup.png" class="brand-lockup" alt="Prism"/>
                    <Logout screen=screen token=token context=LogoutContext {
                        selected, articles, recent, query, category
                    }/>
                </header>
            </Show>
            {move || match screen.get() {
                Screen::Splash => view! { <Splash/> }.into_any(),
                Screen::Onboarding(step) => view! { <Onboarding screen=screen step=step/> }.into_any(),
                Screen::Home => view! {
                    <Home screen=screen token=token articles=articles selected=selected category=category
                        query=query sort=sort loading=loading error=error refresh=refresh/>
                }.into_any(),
                Screen::Search => view! {
                    <Explore screen=screen articles=articles selected=selected category=category recent=recent
                        query=query sort=sort loading=loading error=error refresh=refresh/>
                }.into_any(),
                Screen::Briefing => view! { <Briefing screen=screen token=token selected=selected/> }.into_any(),
                Screen::Login | Screen::Register => view! { <Account screen=screen token=token/> }.into_any(),
                Screen::Terms => view! { <Terms screen=screen/> }.into_any(),
                Screen::Interests => view! { <Interests screen=screen token=token/> }.into_any(),
                Screen::Saved => view! { <Saved screen=screen token=token selected=selected/> }.into_any(),
                Screen::Comments => view! { <Records screen=screen token=token selected=selected thoughts=false/> }.into_any(),
                Screen::Thoughts => view! { <Records screen=screen token=token selected=selected thoughts=true/> }.into_any(),
                Screen::Notifications => view! { <Mock screen=screen title="알림"/> }.into_any(),
                Screen::Rewards => view! { <Mock screen=screen title="보상"/> }.into_any(),
            }}
            {move || if !matches!(screen.get(), Screen::Splash | Screen::Onboarding(_) | Screen::Login | Screen::Register | Screen::Terms | Screen::Interests) {
                view! { <nav class="tab-bar" aria-label="주요 메뉴">
                    <button on:click=move |_| { query.set(String::new()); screen.set(Screen::Home); }>"홈"</button>
                    <button on:click=move |_| screen.set(Screen::Search)>"탐색"</button>
                    <button on:click=move |_| screen.set(core::require_account(token.get().is_some(), Screen::Saved))>"저장"</button>
                    <button on:click=move |_| screen.set(core::require_account(token.get().is_some(), Screen::Thoughts))>"기록"</button>
                </nav> }.into_any()
            } else { view! { <span></span> }.into_any() }}
        </main>
    }
}
