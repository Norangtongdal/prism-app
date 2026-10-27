//! Shared navigation contract for the issue detail tabs.
use crate::types::Screen;
use leptos::prelude::*;

#[component]
pub fn IssueTabs(active: Screen, on_navigate: Callback<Screen>) -> impl IntoView {
    let items = [(Screen::Briefing, "브리핑"), (Screen::Comments, "댓글"), (Screen::OpinionMap, "의견 지도")];
    view! {
        <nav class="briefing-tabs" aria-label="이슈 메뉴">
            {items.into_iter().map(|(target, label)| {
                let active_now = active == target;
                view! { <button type="button" class=if active_now { "tab active" } else { "tab" }
                    aria-current=if active_now { "page" } else { "false" }
                    on:click=move |_| on_navigate.run(target)>{label}</button> }
            }).collect_view()}
        </nav>
    }
}
