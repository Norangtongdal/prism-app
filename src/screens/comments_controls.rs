//! Comments sort dropdown and tone-filter sheet controls.
use crate::types::{CommentSort, Screen};
use leptos::prelude::*;

pub(super) struct ControlsState {
    pub sort: RwSignal<CommentSort>,
    pub sort_menu_open: RwSignal<bool>,
    pub tone_filter: RwSignal<bool>,
    pub filter_sheet_open: RwSignal<bool>,
    pub block_count: RwSignal<u32>,
    pub screen: RwSignal<Screen>,
}

pub(super) fn render(state: ControlsState) -> AnyView {
    let ControlsState { sort, sort_menu_open, tone_filter, filter_sheet_open, block_count, screen } = state;
    let chrome = super::comments_view_sheets::sheet_chrome();
    let options = [
        (CommentSort::Newest, "최신순"),
        (CommentSort::Reactions, "반응순"),
        (CommentSort::Diverse, "다양한 의견 보기"),
    ];
    view! { <>
        <div class="comments-filter-row">
            <button type="button" class="comments-filter-trigger" aria-haspopup="dialog"
                aria-expanded=move || filter_sheet_open.get().to_string()
                on:click=move |_| filter_sheet_open.set(true)>
                <span class="comments-filter-pill">
                    {move || if tone_filter.get() { "AI 톤 필터 켜짐" } else { "AI 톤 필터 꺼짐" }}
                </span>
            </button>
        </div>
        <div class="comments-sort-bar">
            <button type="button" class="sort-chip" aria-haspopup="menu"
                aria-expanded=move || sort_menu_open.get()
                on:click=move |_| sort_menu_open.update(|open| *open = !*open)>
                {move || match sort.get() { CommentSort::Newest => "최신순", CommentSort::Reactions => "반응순", CommentSort::Diverse => "다양한 의견 보기" }}" ⌄"
            </button>
            {move || if sort_menu_open.get() {
                view! { <div class="comments-sort-menu" role="menu">
                    {options.into_iter().map(|(value, label)| view! {
                        <button type="button" role="menuitem" class="sort-option"
                            on:click=move |_| { sort.set(value); sort_menu_open.set(false); }>{label}</button>
                    }).collect_view()}
                </div> }.into_any()
            } else { view! { <span></span> }.into_any() }}
        </div>
        {move || if filter_sheet_open.get() {
            view! {
                <div class="comments-sheet-overlay" role="presentation" on:click=move |_| filter_sheet_open.set(false)>
                    <section class="comments-sheet" role="dialog" aria-modal="true" aria-label="댓글 필터"
                        on:click=|ev| ev.stop_propagation()>
                        <div class=chrome.handle aria-hidden="true"></div>
                        <header class=chrome.header>
                            <h2>"댓글 필터"</h2>
                            <button type="button" class=chrome.close aria-label="닫기" on:click=move |_| filter_sheet_open.set(false)>"×"</button>
                        </header>
                        <button type="button" class="tone-filter-toggle" role="switch" aria-checked=move || tone_filter.get()
                            on:click=move |_| tone_filter.update(|enabled| *enabled = !*enabled)>
                            {move || if tone_filter.get() { "☑ 공격적인 표현 숨기기" } else { "□ 공격적인 표현 숨기기" }}
                        </button>
                        <p>"욕설·혐오·인신공격이 담긴 댓글을 가려요. 가려진 댓글은 '허용 범위 내 보기'로 다듬어진 문장을 볼 수 있어요."</p>
                        <button type="button" class="blocked-users-row"
                            on:click=move |_| { filter_sheet_open.set(false); screen.set(Screen::Settings); }>
                            <span>"차단한 사용자 관리"</span><span>{format!("{}명", block_count.get())}</span>
                        </button>
                    </section>
                </div>
            }.into_any()
        } else { view! { <span></span> }.into_any() }}
    </> }.into_any()
}
