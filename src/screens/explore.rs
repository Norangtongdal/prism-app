//! Section 03 (Figma 15:1281–15:1650): Search. Network I/O stays in the
//! parent; this component only edits shared filter signals and renders the
//! Home IssuePost card for results.
use {
    super::{
        explore_logic::{ExploreState, MAX_QUERY_CHARS, classify, normalize_query, remember},
        home::{HomeContext, HomeState},
        home_issue::HomeIssueCard,
        states::{EmptyState, ErrorState, LoadingState},
    },
    crate::{
        api,
        types::{Article, Issue, Screen},
    },
    leptos::{ev::SubmitEvent, html, prelude::*, task::spawn_local},
};

#[component]
pub fn Explore(
    screen: RwSignal<Screen>,
    articles: RwSignal<Vec<Article>>,
    selected: RwSignal<Option<Article>>,
    category: RwSignal<String>,
    query: RwSignal<String>,
    recent: RwSignal<Vec<String>>,
    sort: RwSignal<String>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    refresh: RwSignal<u32>,
) -> impl IntoView {
    #[cfg(debug_assertions)]
    let initial_draft = match crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::search_fixture) {
        Some(crate::debug::SearchFixture::Typing) => "통행".to_string(),
        Some(crate::debug::SearchFixture::Results) => "환경".to_string(),
        Some(crate::debug::SearchFixture::NoResults) => "우주 정거장".to_string(),
        _ => String::new(),
    };
    #[cfg(not(debug_assertions))]
    let initial_draft = String::new();
    let draft = RwSignal::new(initial_draft);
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
            false,
            loading.get(),
            !error.get().is_empty(),
            articles.with(Vec::len),
        )
    });

    // Debug fixture seeding (debug builds only).
    #[cfg(debug_assertions)]
    if let Some(fx) = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::search_fixture) {
        match fx {
            crate::debug::SearchFixture::Recent => {
                recent.set(vec!["교육 과정 개편".to_string()]);
            },
            crate::debug::SearchFixture::EmptyRecent => {
                recent.set(Vec::new());
            },
            crate::debug::SearchFixture::Typing => {
                recent.set(vec!["교육 과정 개편".to_string()]);
            },
            crate::debug::SearchFixture::Results => {
                query.set("환경".to_string());
                articles.set(vec![
                    Article {
                        id: 1,
                        title: "환경 이슈 A".to_string(),
                        url: "https://example.com/search/1".to_string(),
                        provider: "출처 1".to_string(),
                        category: "환경".to_string(),
                        published_at: "2026-10-27T10:00:00Z".to_string(),
                        summary: Some("요약 A".to_string()),
                        ai_generated: true,
                        summary_model: Some("debug-fixture".to_string()),
                    },
                    Article {
                        id: 2,
                        title: "환경 이슈 B".to_string(),
                        url: "https://example.com/search/2".to_string(),
                        provider: "출처 2".to_string(),
                        category: "환경".to_string(),
                        published_at: "2026-10-27T09:00:00Z".to_string(),
                        summary: Some("요약 B".to_string()),
                        ai_generated: true,
                        summary_model: Some("debug-fixture".to_string()),
                    },
                ]);
                loading.set(false);
                error.set(String::new());
            },
            crate::debug::SearchFixture::NoResults => {
                query.set("우주 정거장".to_string());
                articles.set(Vec::new());
                loading.set(false);
                error.set(String::new());
            },
        }
    }

    let token = RwSignal::new(None::<String>);
    let interest_return_to = RwSignal::new(Screen::Search);
    let home_state = HomeState::new(None);
    let home_context = HomeContext {
        screen,
        token,
        selected_article: selected,
        category,
        sort,
        interest_return_to,
        state: home_state,
    };

    let clear_query = move || {
        draft.set(String::new());
        query.set(String::new());
        focus_input();
    };

    // Live search: the API serves 20 rows per page with an offset cap, so the
    // Results view offers 더 불러오기 while a full page came back. Debug
    // fixtures bypass the API entirely (README policy).
    #[cfg(debug_assertions)]
    let is_search_fixture = crate::debug::frame_from_query()
        .and_then(crate::debug::DebugFrame::search_fixture)
        .is_some();
    #[cfg(not(debug_assertions))]
    let is_search_fixture = false;
    let page = RwSignal::new(crate::pagination::Pagination::default());
    let loading_more = RwSignal::new(false);
    let generation = RwSignal::new(0_u64);
    let fetch_page = move |fresh: bool| {
        let Some(term) = normalize_query(&query.get_untracked()) else { return; };
        let offset = if fresh { 0 } else { page.with(crate::pagination::Pagination::offset) };
        generation.update(|g| *g += 1);
        let run = generation.get_untracked();
        if fresh {
            page.set(crate::pagination::Pagination::default());
            articles.set(Vec::new());
            error.set(String::new());
        }
        loading.set(true);
        spawn_local(async move {
            let result = api::search_articles(&term, offset).await;
            if generation.get_untracked() != run { return; }
            loading.set(false);
            match result {
                Ok(data) => {
                    let count = data.items.len();
                    if fresh {
                        articles.set(data.items);
                    } else {
                        articles.update(|items| crate::pagination::merge_page(items, data.items, offset));
                    }
                    page.update(|state| state.accept_page(count));
                    loading_more.set(false);
                }
                Err(message) => {
                    loading_more.set(false);
                    if fresh { error.set(message); }
                }
            }
        });
    };
    // Committed searches always fetch page 1; debug fixtures keep their data.
    Effect::new(move |_| {
        let committed = query.get();
        if !committed.is_empty() && !is_search_fixture {
            fetch_page(true);
        }
    });
    let load_more = move |_| {
        let can_load_more = page.with(|state| state.can_load_more());
        if can_load_more {
            page.update(|state| {
                state.next_page();
            });
            loading_more.set(true);
            fetch_page(false);
        }
    };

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
                        on:click=move |_| clear_query()>"✕"</button>
                </Show>
                <Show when=move || state.get() == ExploreState::Typing>
                    <button type="button" class="text-button search-cancel"
                        on:click=move |_| draft.set(query.get_untracked())>"취소"</button>
                </Show>
            </form>

            {move || match state.get() {
                ExploreState::Initial => view! {
                    <div class="recent" aria-labelledby="recent-title">
                        <h2 id="recent-title">"최근 검색어"</h2>
                        {move || if recent.with(Vec::is_empty) {
                            view! { <p class="recent-empty">"최근 검색한 이슈가 없어요"</p> }.into_any()
                        } else {
                            view! { <ul class="recent-list">{recent.get().into_iter().map(|term| {
                                let run = term.clone(); let drop = term.clone();
                                view! { <li class="recent-row">
                                    <button type="button" class="text-button recent-keyword" on:click=move |_| commit(run.clone())>{term.clone()}</button>
                                    <button type="button" class="text-button" aria-label=format!("검색어 삭제: {term}")
                                        on:click=move |_| recent.update(|items| items.retain(|item| *item != drop))>"✕"</button>
                                </li> }
                            }).collect_view()}</ul> }.into_any()
                        }}
                    </div>
                }.into_any(),
                ExploreState::Typing => view! {
                    <div class="recent" aria-labelledby="recent-title">
                        <h2 id="recent-title">"최근 검색어"</h2>
                        {move || if recent.with(Vec::is_empty) {
                            view! { <p class="recent-empty">"최근 검색한 이슈가 없어요"</p> }.into_any()
                        } else {
                            view! { <ul class="recent-list">{recent.get().into_iter().map(|term| {
                                let run = term.clone(); let drop = term.clone();
                                view! { <li class="recent-row">
                                    <button type="button" class="text-button recent-keyword" on:click=move |_| commit(run.clone())>{term.clone()}</button>
                                    <button type="button" class="text-button" aria-label=format!("검색어 삭제: {term}")
                                        on:click=move |_| recent.update(|items| items.retain(|item| *item != drop))>"✕"</button>
                                </li> }
                            }).collect_view()}</ul> }.into_any()
                        }}
                    </div>
                }.into_any(),
                ExploreState::Loading if articles.with(Vec::is_empty) => view! { <LoadingState label="검색 중…"/> }.into_any(),
                ExploreState::Loading => view! {
                    <p class="result-count" role="status">{move || format!("검색 결과 {}", articles.with(Vec::len))}</p>
                    <ul class="home-issue-list">{move || articles.get().into_iter().map(|article| {
                        let issue = article_to_issue(&article);
                        view! { <HomeIssueCard context=home_context issue=issue/> }
                    }).collect_view()}</ul>
                    {if loading_more.get() {
                        view! { <div class="home-load-more" role="status" aria-live="polite">
                            <img src="public/brand/spinner.png" alt=""/><span>"이슈를 더 불러오고 있어요"</span>
                        </div> }.into_any()
                    } else if page.with(crate::pagination::Pagination::can_load_more) {
                        view! { <button type="button" class="home-load-more-button" on:click=load_more>
                            "더 불러오기"
                        </button> }.into_any()
                    } else {
                        view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
                    }}
                }.into_any(),
                ExploreState::Failed => view! {
                    <ErrorState title="검색하지 못했어요" message=error.get()
                        retry_label="다시 시도" retrying=loading
                        on_retry=move |()| refresh.update(|n| *n = n.wrapping_add(1))/>
                }.into_any(),
                ExploreState::NoResults => view! {
                    <EmptyState title=format!("'{}' 검색 결과가 없어요", query.get())
                        message="다른 검색어로 다시 찾아보세요"
                        action_label="검색어 바꾸기" on_action=move |()| focus_input()/>
                }.into_any(),
                ExploreState::Results => view! {
                    <p class="result-count" role="status">{move || format!("검색 결과 {}", articles.with(Vec::len))}</p>
                    <ul class="home-issue-list">{move || articles.get().into_iter().map(|article| {
                        let issue = article_to_issue(&article);
                        view! { <HomeIssueCard context=home_context issue=issue/> }
                    }).collect_view()}</ul>
                    {if loading_more.get() {
                        view! { <div class="home-load-more" role="status" aria-live="polite">
                            <img src="public/brand/spinner.png" alt=""/><span>"이슈를 더 불러오고 있어요"</span>
                        </div> }.into_any()
                    } else if page.with(crate::pagination::Pagination::can_load_more) {
                        view! { <button type="button" class="home-load-more-button" on:click=load_more>
                            "더 불러오기"
                        </button> }.into_any()
                    } else {
                        view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
                    }}
                }.into_any(),
            }}
        </section>
    }
}

fn article_to_issue(article: &Article) -> Issue {
    Issue {
        id: article.id,
        title: article.title.clone(),
        category: article.category.clone(),
        updated_at: 0,
        summary: article.summary.clone(),
        ai_generated: article.ai_generated,
        summary_model: article.summary_model.clone(),
        comment_count: 0,
        recommendation_interest: None,
        articles: vec![article.clone()],
    }
}
