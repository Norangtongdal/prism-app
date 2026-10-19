//! Section 03 (Figma 14:670): category filter, sort menu and search states (IA05–IA07, M02).
//! Network I/O stays in the parent; this component only edits shared filter signals.
use super::states::{EmptyState, ErrorState, LoadingState};
use crate::types::{Article, Screen, CATEGORIES};
use leptos::{ev::SubmitEvent, html, prelude::*};

const MAX_QUERY_CHARS: usize = 80;
const MAX_RECENT: usize = 10;
const SORTS: [(&str, &str); 2] = [
    ("recommended", "추천순 (최근 등록 기준)"),
    ("newest", "최신순"),
];

/// Visible state of the search screen, derived from pure inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExploreState {
    Initial,
    Typing,
    Loading,
    Failed,
    NoResults,
    Results,
}

pub fn classify(
    draft: &str,
    committed: &str,
    has_category: bool,
    loading: bool,
    failed: bool,
    count: usize,
) -> ExploreState {
    let draft = draft.trim();
    match () {
        _ if draft.is_empty() && !has_category => ExploreState::Initial,
        _ if draft != committed => ExploreState::Typing,
        _ if loading => ExploreState::Loading,
        _ if failed => ExploreState::Failed,
        _ if count == 0 => ExploreState::NoResults,
        _ => ExploreState::Results,
    }
}

/// Trims and bounds a search term; returns `None` for blank input.
pub fn normalize_query(raw: &str) -> Option<String> {
    let term: String = raw.trim().chars().take(MAX_QUERY_CHARS).collect();
    (!term.is_empty()).then_some(term)
}

/// Moves `term` to the front of the in-memory history without duplicates.
pub fn remember(recent: &mut Vec<String>, term: &str) {
    recent.retain(|item| item != term);
    recent.insert(0, term.to_string());
    recent.truncate(MAX_RECENT);
}

fn sort_label(value: &str) -> &'static str {
    SORTS
        .iter()
        .find(|(key, _)| *key == value)
        .map_or("정렬", |(_, label)| label)
}

#[component]
pub fn Explore(
    screen: RwSignal<Screen>,
    articles: RwSignal<Vec<Article>>,
    selected: RwSignal<Option<Article>>,
    category: RwSignal<String>,
    query: RwSignal<String>,
    sort: RwSignal<String>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    refresh: RwSignal<u32>,
) -> impl IntoView {
    let draft = RwSignal::new(query.get_untracked());
    // NOTE: Session-only history; it is not persisted and resets when this screen unmounts.
    let recent = RwSignal::new(Vec::<String>::new());
    let category_open = RwSignal::new(false);
    let sort_open = RwSignal::new(false);
    let input_ref = NodeRef::<html::Input>::new();
    let focus_input = move || {
        if let Some(input) = input_ref.get_untracked() {
            let _ = input.focus();
        }
    };
    let commit = move |raw: String| {
        let Some(term) = normalize_query(&raw) else {
            draft.set(String::new());
            query.set(String::new());
            return;
        };
        recent.update(|items| remember(items, &term));
        draft.set(term.clone());
        query.set(term);
    };
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        commit(draft.get_untracked());
    };
    let state = Memo::new(move |_| {
        classify(
            &draft.get(),
            &query.get(),
            !category.get().is_empty(),
            loading.get(),
            !error.get().is_empty(),
            articles.with(Vec::len),
        )
    });

    view! {
        <section class="page explore" aria-labelledby="explore-title">
            <h1 id="explore-title">"검색"</h1>
            <form class="search-row" role="search" on:submit=on_submit>
                <label for="explore-search" class="visually-hidden">"이슈 검색어"</label>
                <input id="explore-search" node_ref=input_ref type="search" enterkeyhint="search"
                    maxlength=MAX_QUERY_CHARS.to_string() placeholder="궁금한 이슈를 검색해 보세요"
                    prop:value=move || draft.get()
                    on:input=move |ev| {
                        let value = event_target_value(&ev);
                        if value.trim().is_empty() { query.set(String::new()); }
                        draft.set(value);
                    }/>
                <Show when=move || !draft.get().is_empty()>
                    <button type="button" class="text-button" aria-label="검색어 지우기"
                        on:click=move |_| { draft.set(String::new()); query.set(String::new()); focus_input(); }>"✕"</button>
                </Show>
                <Show when=move || state.get() == ExploreState::Typing>
                    <button type="button" class="text-button"
                        on:click=move |_| draft.set(query.get_untracked())>"취소"</button>
                </Show>
                <button type="submit">"검색"</button>
            </form>

            <div class="heading explore-controls">
                <div class="menu">
                    <button type="button" class="menu-trigger" aria-haspopup="true"
                        aria-expanded=move || category_open.get().to_string()
                        class:active=move || !category.get().is_empty()
                        on:click=move |_| { sort_open.set(false); category_open.update(|open| *open = !*open); }>
                        {move || { let name = category.get(); if name.is_empty() { "전체 분야".to_string() } else { name } }} " ⌄"
                    </button>
                    <Show when=move || category_open.get()>
                        <div class="menu-list" role="group" aria-label="분야 선택">
                            {std::iter::once("").chain(CATEGORIES).map(|name| view! {
                                <button type="button" aria-pressed=move || (category.get() == name).to_string()
                                    class:active=move || category.get() == name
                                    on:click=move |_| { category.set(name.to_string()); category_open.set(false); }>
                                    {if name.is_empty() { "전체 분야" } else { name }}
                                </button>
                            }).collect_view()}
                        </div>
                    </Show>
                </div>
                <div class="menu">
                    <button type="button" class="menu-trigger" aria-haspopup="true"
                        aria-expanded=move || sort_open.get().to_string()
                        on:click=move |_| { category_open.set(false); sort_open.update(|open| *open = !*open); }>
                        {move || sort_label(&sort.get())} " ⌄"
                    </button>
                    <Show when=move || sort_open.get()>
                        <div class="menu-list" role="group" aria-label="정렬 선택">
                            {SORTS.into_iter().map(|(value, label)| view! {
                                <button type="button" aria-pressed=move || (sort.get() == value).to_string()
                                    class:active=move || sort.get() == value
                                    on:click=move |_| { sort.set(value.to_string()); sort_open.set(false); }>{label}</button>
                            }).collect_view()}
                        </div>
                    </Show>
                </div>
            </div>

            {move || match state.get() {
                ExploreState::Initial => view! {
                    <div class="recent" aria-labelledby="recent-title">
                        <h2 id="recent-title">"최근 검색어"</h2>
                        <p class="description">"이번 화면에서 검색한 기록만 표시하며 기기에 저장하지 않습니다."</p>
                        {move || if recent.with(Vec::is_empty) {
                            view! { <p class="state">"최근 검색한 이슈가 없어요"</p> }.into_any()
                        } else {
                            view! { <ul class="recent-list">{recent.get().into_iter().map(|term| {
                                let run = term.clone(); let drop = term.clone();
                                view! { <li class="recent-row">
                                    <button type="button" class="text-button" on:click=move |_| commit(run.clone())>{term.clone()}</button>
                                    <button type="button" class="text-button" aria-label=format!("검색어 삭제: {term}")
                                        on:click=move |_| recent.update(|items| items.retain(|item| *item != drop))>"✕"</button>
                                </li> }
                            }).collect_view()}</ul> }.into_any()
                        }}
                    </div>
                }.into_any(),
                ExploreState::Typing => view! {
                    <p class="state" role="status">"검색 버튼이나 Enter를 누르면 결과를 보여드려요."</p>
                }.into_any(),
                ExploreState::Loading => view! { <LoadingState label="검색 중…"/> }.into_any(),
                ExploreState::Failed => view! {
                    <ErrorState title="검색하지 못했어요" message=error.get()
                        retry_label="다시 시도" retrying=loading
                        on_retry=move |()| refresh.update(|n| *n = n.wrapping_add(1))/>
                }.into_any(),
                ExploreState::NoResults => view! {
                     <EmptyState title=if query.get().is_empty() { "이 분야에 등록된 기사가 없어요".to_string() } else { format!("'{}' 검색 결과가 없어요", query.get()) }
                         message="다른 검색어로 다시 찾아보거나 분야 필터를 바꿔 보세요."
                        action_label="검색어 바꾸기" on_action=move |()| focus_input()/>
                }.into_any(),
                ExploreState::Results => view! {
                    <p class="result-count" role="status">{move || format!("검색 결과 {}", articles.with(Vec::len))}</p>
                    <div class="article-list">{move || articles.get().into_iter().map(|article| {
                        let label = format!("{} · {}", article.category, article.provider);
                        let title = article.title.clone();
                        view! { <button type="button" class="article-card"
                            on:click=move |_| { selected.set(Some(article.clone())); screen.set(Screen::Briefing); }>
                            <small>{label}</small><strong>{title}</strong><span>"브리핑과 출처 보기 →"</span>
                        </button> }
                    }).collect_view()}</div>
                }.into_any(),
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_cover_success_empty_failure_and_typing() {
        assert_eq!(
            classify("", "", false, false, false, 3),
            ExploreState::Initial
        );
        assert_eq!(
            classify("", "", true, true, false, 0),
            ExploreState::Loading
        );
        assert_eq!(classify("", "", true, false, true, 0), ExploreState::Failed);
        assert_eq!(
            classify("", "", true, false, false, 0),
            ExploreState::NoResults
        );
        assert_eq!(
            classify("", "", true, false, false, 2),
            ExploreState::Results
        );
        assert_eq!(
            classify("통행", "", false, false, false, 0),
            ExploreState::Typing
        );
        assert_eq!(
            classify("통행", "통행", false, true, false, 0),
            ExploreState::Loading
        );
        assert_eq!(
            classify("통행", "통행", false, false, true, 0),
            ExploreState::Failed
        );
        assert_eq!(
            classify("우주", "우주", false, false, false, 0),
            ExploreState::NoResults
        );
        assert_eq!(
            classify(" 환경 ", "환경", false, false, false, 2),
            ExploreState::Results
        );
    }

    #[test]
    fn query_normalization_rejects_blank_and_bounds_length() {
        assert_eq!(normalize_query("   "), None);
        assert_eq!(normalize_query(" 대기질 ").as_deref(), Some("대기질"));
        let long = "가".repeat(MAX_QUERY_CHARS + 5);
        assert_eq!(
            normalize_query(&long).map(|t| t.chars().count()),
            Some(MAX_QUERY_CHARS)
        );
        assert_eq!(
            normalize_query(&"가".repeat(80)).unwrap().chars().count(),
            80
        );
        assert_eq!(
            normalize_query(&"가".repeat(81)).unwrap().chars().count(),
            80
        );
    }

    #[test]
    fn recent_history_dedupes_and_caps() {
        let mut recent = Vec::new();
        for n in 0..(MAX_RECENT + 2) {
            remember(&mut recent, &n.to_string());
        }
        remember(&mut recent, "5");
        assert_eq!(recent.len(), MAX_RECENT);
        assert_eq!(recent[0], "5");
        assert_eq!(recent.iter().filter(|t| *t == "5").count(), 1);
        assert_eq!(sort_label("recommended"), "추천순 (최근 등록 기준)");
    }
}
