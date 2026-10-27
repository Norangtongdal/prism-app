//! Figma IA03 interests: persistent account preferences and frame fixtures.
use super::interests_logic::{
    InterestContext, Load, debug_choices, icon_name, load_interests, save_interests, set_all, toggle_choice,
};
use crate::{
    components::PrismChip,
    types::{CATEGORIES, Screen},
};
use leptos::prelude::*;

#[component]
pub fn Interests(screen: RwSignal<Screen>, token: RwSignal<Option<String>>) -> impl IntoView {
    let fixture = debug_choices();
    let debug_mode = fixture.is_some();
    let choices = RwSignal::new(fixture.unwrap_or_default());
    let load = RwSignal::new(if debug_mode {
        Load::Ready
    } else {
        Load::Loading
    });
    let load_error = RwSignal::new(String::new());
    let save_error = RwSignal::new(String::new());
    let saving = RwSignal::new(false);
    let reload = RwSignal::new(0_u32);
    let context = InterestContext {
        screen,
        token,
        choices,
        load,
        load_error,
        save_error,
        saving,
        debug_mode,
        load_epoch: RwSignal::new(crate::core::RequestEpoch::default()),
        save_epoch: RwSignal::new(crate::core::RequestEpoch::default()),
    };
    load_interests(context, reload);
    let count = move || choices.get().len();
    let all_selected = move || {
        CATEGORIES
            .iter()
            .all(|name| choices.get().iter().any(|c| c == name))
    };

    view! { <section class="auth-screen interests-screen" aria-labelledby="interests-title">
        <AuthTopBar on_back=move |_| screen.set(Screen::Terms)/>
        <div class="interests-body">
            <h1 id="interests-title">"관심 있는 분야를"<br/>"골라주세요"</h1>
            <p class="interests-description">"고른 분야의 이슈를 먼저 보여드려요. 나중에 설정에서 언제든 바꿀 수 있어요."</p>
            {move || interest_content(context, reload, count(), all_selected())}
        </div>
    </section> }
}

fn interest_content(context: InterestContext, reload: RwSignal<u32>, count: usize, all_selected: bool) -> AnyView {
    match (context.token.get().is_some() || context.debug_mode, context.load.get()) {
        (false, _) => view! { <p class="state" role="alert">"관심 분야를 저장하려면 로그인해 주세요."</p> }.into_any(),
        (true, Load::Loading) => view! { <p class="state" role="status">"관심 분야를 불러오는 중…"</p> }.into_any(),
        (true, Load::Failed) => view! { <div class="state" role="alert"><p>{context.load_error.get()}</p>
            <button on:click=move |_| reload.update(|value| *value += 1)>"다시 시도"</button></div> }.into_any(),
        (true, Load::Ready) => view! { <>
            <SelectionHeader count=count all_selected=all_selected choices=context.choices saving=context.saving/>
            <div class="interest-grid" role="group" aria-label="관심 분야"><InterestGrid choices=context.choices saving=context.saving/></div>
            <InterestActions context=context count=count/>
        </> }.into_any(),
    }
}

#[component]
fn SelectionHeader(
    count: usize,
    all_selected: bool,
    choices: RwSignal<Vec<String>>,
    saving: RwSignal<bool>,
) -> impl IntoView {
    view! { <div class="interest-selection-row">
        <p class=if count == 0 { "selection-count is-empty" } else { "selection-count" } role="status">
            {if count == 0 { "선택한 분야 없음".to_owned() } else { format!("{count}개 선택됨") }}
        </p>
        <button type="button" class="select-all" disabled=saving on:click=move |_| set_all(choices, all_selected)>
            {if all_selected { "전체 해제" } else { "전체 선택" }}
        </button>
    </div> }
}

#[component]
fn InterestActions(context: InterestContext, count: usize) -> impl IntoView {
    let on_save = save_interests(context);
    view! { <footer class="interest-actions">
        {if count == 0 { Some(view! { <p class="interest-hint">"관심 분야를 1개 이상 골라주세요"</p> }) } else { None }}
        <p class="field-error" role="alert">{move || context.save_error.get()}</p>
        <button type="button" class="prism-button prism-button--primary" disabled=move || count == 0 || context.saving.get()
            aria-busy=move || context.saving.get().to_string() on:click=on_save>
            {move || if context.saving.get() { "저장 중" } else { "완료" }}
        </button>
    </footer> }
}

#[component]
fn InterestGrid(choices: RwSignal<Vec<String>>, saving: RwSignal<bool>) -> impl IntoView {
    move || {
        CATEGORIES
            .into_iter()
            .map(|name| {
                let selected = choices.get().iter().any(|choice| choice == name);
                let icon = format!("public/brand/icons/{}.svg", icon_name(name));
                view! {
                    <PrismChip label=name.to_owned() icon=icon selected=selected disabled=saving.get()
                        on_click=move |_| choices.update(|items| toggle_choice(items, name))/>
                }
            })
            .collect_view()
    }
}

#[component]
pub(crate) fn AuthTopBar(on_back: impl Fn(leptos::ev::MouseEvent) + 'static) -> impl IntoView {
    view! { <header class="auth-topbar">
        <button type="button" class="auth-back" aria-label="뒤로 가기" on:click=on_back>
            <img src="public/brand/icons/arrow-left.svg" alt=""/>
        </button>
        <span></span>
    </header> }
}
