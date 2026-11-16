//! Comments sort dropdown and tone-filter sheet controls.
use {
  crate::types::{CommentSort, Screen},
  leptos::prelude::*,
};

pub(super) struct ControlsState {
  pub sort:              RwSignal<CommentSort>,
  pub sort_menu_open:    RwSignal<bool>,
  pub tone_filter:       RwSignal<bool>,
  pub filter_sheet_open: RwSignal<bool>,
  pub block_count:       RwSignal<u32>,
  pub screen:            RwSignal<Screen>,
}

pub(super) fn render(state: ControlsState) -> AnyView {
  let ControlsState {
    sort,
    sort_menu_open,
    tone_filter,
    filter_sheet_open,
    block_count,
    screen,
  } = state;
  let options = [
    (CommentSort::Newest, "최신순"),
    (CommentSort::Reactions, "반응순"),
    (CommentSort::Diverse, "다양한 의견 보기"),
  ];
  view! { <>
        // HIDDEN (MVP E/D2): 정렬·톤 필터 진입점. MVP 댓글은 최신순 고정이라
        // 트리거를 숨기고, 시트·필터 구현은 사후 삭제 패스까지 보존한다.
        <div class="comments-controls-row" hidden=true>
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
          <div class="comments-filter-row">
            <button type="button" class="comments-filter-trigger" aria-haspopup="dialog"
                aria-expanded=move || filter_sheet_open.get().to_string()
                on:click=move |_| filter_sheet_open.set(true)>
                <span class="comments-filter-pill">
                    {move || if tone_filter.get() { "AI 톤 필터 켜짐" } else { "AI 톤 필터 꺼짐" }}
                </span>
            </button>
          </div>
        </div>
        <Show when=move || filter_sheet_open.get()>
        <super::sheets::SheetShell open=Signal::derive(move || filter_sheet_open.get())
            on_close=Callback::new(move |()| filter_sheet_open.set(false))
            title="댓글 필터" overlay_class="comments-sheet-overlay" section_class="comments-sheet">
            <button type="button" class="tone-filter-toggle" role="switch" aria-checked=move || tone_filter.get()
                on:click=move |_| tone_filter.update(|enabled| *enabled = !*enabled)>
                {move || if tone_filter.get() { "☑ 공격적인 표현 숨기기" } else { "□ 공격적인 표현 숨기기" }}
            </button>
            <p>"욕설·혐오·인신공격이 담긴 댓글을 가려요. 가려진 댓글은 '허용 범위 내 보기'로 다듬어진 문장을 볼 수 있어요."</p>
            <button type="button" class="blocked-users-row"
                on:click=move |_| { filter_sheet_open.set(false); screen.set(Screen::Settings); }>
                <span>"차단한 사용자 관리"</span><span>{format!("{}명", block_count.get())}</span>
            </button>
        </super::sheets::SheetShell>
        </Show>
    </> }.into_any()
}
