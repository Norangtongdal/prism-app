//! Shared Activity navigation, remote loading state, and compact formatting helpers.
use crate::types::Screen;
use leptos::{html, prelude::*};

#[derive(Clone, Debug, PartialEq)]
pub enum Load<T> { Loading, Ready(T), Failed(String) }

pub fn thought_date(seconds: i64) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(seconds as f64 * 1000.0));
    format!("{}월 {}일", date.get_month() + 1, date.get_date())
}

#[component]
pub fn ActivityTabs(screen: RwSignal<Screen>, current: Screen, #[prop(optional)] on_navigate: Option<Callback<Screen>>) -> impl IntoView {
    let tab = move |target: Screen, label: &'static str| {
        let navigation = on_navigate;
        view! { <button role="tab" class="activity-tab" class:active=current == target
            aria-selected=if current == target { "true" } else { "false" }
            on:click=move |_| if let Some(callback) = navigation { callback.run(target); } else { screen.set(target); }>{label}</button> }
    };
    view! { <div class="activity-tabs" role="tablist" aria-label="내 활동">
        {tab(Screen::Saved, "저장한 이슈")}{tab(Screen::ActivityComments, "내 댓글")}{tab(Screen::Thoughts, "생각 기록")}
    </div> }
}

pub fn empty_state(title: &'static str, body: &'static str, action: &'static str, screen: RwSignal<Screen>, target: Screen) -> AnyView {
    view! { <div class="empty-state" role="status">
        <img src="public/brand/character-thinking.png" alt="" class="empty-character"/>
        <strong>{title}</strong><p>{body}</p><button on:click=move |_| screen.set(target)>{action}</button>
    </div> }.into_any()
}

#[component]
pub fn ActivityScrollPane(index: usize, positions: RwSignal<[i32; 3]>, children: Children) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(element) = node.get() {
            element.set_scroll_top(positions.get()[index]);
        }
    });
    view! { <div class="activity-scroll-pane" node_ref=node on:scroll=move |_| {
        if let Some(element) = node.get() { positions.update(|values| values[index] = element.scroll_top()); }
    }>{children()}</div> }
}

#[component]
pub fn Records(
    screen: RwSignal<Screen>, token: RwSignal<Option<String>>, selected: RwSignal<Option<crate::types::Article>>,
    /// The app-level issue-id signal threaded into the detail openers.
    selected_issue: RwSignal<Option<i64>>,
    thoughts: bool,
    #[prop(optional)] dirty: Option<RwSignal<bool>>, #[prop(optional)] leave_to: Option<RwSignal<Option<Screen>>>,
    #[prop(optional)] positions: Option<RwSignal<[i32; 3]>>,
) -> impl IntoView {
    let positions = positions.unwrap_or(RwSignal::new([0_i32; 3]));
    if thoughts {
        let dirty = dirty.unwrap_or(RwSignal::new(false));
        let leave_to = leave_to.unwrap_or(RwSignal::new(None));
        view! { <crate::screens::activity_thoughts::ThoughtsActivity screen=screen token=token selected=selected selected_issue=selected_issue dirty=dirty leave_to=leave_to positions=positions/> }.into_any()
    } else {
        view! { <crate::screens::activity_comments::ActivityComments screen=screen token=token selected=selected selected_issue=selected_issue reply_target=RwSignal::new(None::<i64>) positions=positions/> }.into_any()
    }
}
