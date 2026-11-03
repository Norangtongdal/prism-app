//! Section 03 (Figma 15:1281–15:1650): Search. Network I/O stays in the
//! parent; this component only edits shared filter signals and renders the
//! Home IssuePost card for results.
use {
    super::{
        explore_logic::{ExploreState, MAX_QUERY_CHARS, classify, normalize_query, remember},
        home::{HomeContext, HomeOverlay, HomeState},
        home_issue::HomeIssueCard,
        states::{EmptyState, ErrorState, LoadingState},
    },
    crate::{
        api,
        types::{Article, Issue, Screen},
    },
    leptos::{ev::SubmitEvent, html, prelude::*, task::spawn_local},
};

/// Figma `15:1522` filter-row label: the active category, or "전체 분야" when the
/// search is unfiltered.
pub fn category_filter_label(category: &str) -> String {
    if category.trim().is_empty() { "전체 분야".to_owned() } else { category.to_owned() }
}

#[component]
pub fn Explore(
    screen: RwSignal<Screen>,
    articles: RwSignal<Vec<Article>>,
    selected: RwSignal<Option<Article>>,
    /// The app-level issue-id signal; Search cards are synthetic per-article
    /// issues and always clear it instead of trusting a stale or synthetic id.
    selected_issue: RwSignal<Option<i64>>,
    category: RwSignal<String>,
    query: RwSignal<String>,
    recent: RwSignal<Vec<String>>,
    sort: RwSignal<String>,
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    refresh: RwSignal<u32>,
    /// The parent's request epoch: the ownership basis for load-more
    /// completions. Parent-scoped, so completions never read disposed state.
    search_epoch: RwSignal<crate::core::RequestEpoch>,
    /// The shell's session token and shared Home state. Search cards must use the
    /// real session and the same authoritative saved set as every other screen;
    /// a private token/state would make every search save a guest action.
    token: RwSignal<Option<String>>,
    home_state: HomeState,
) -> impl IntoView {
    // The draft starts as the committed query: a remount (Saved/other-tab
    // round trip) must show the active search instead of hiding it behind a
    // fresh typing state. Debug fixtures keep their own drafts; a live
    // first entry still starts empty because the committed query is empty.
    #[cfg(debug_assertions)]
    let initial_draft = match crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::search_fixture) {
        Some(crate::debug::SearchFixture::Typing) => "통행".to_string(),
        Some(crate::debug::SearchFixture::Results) => "환경".to_string(),
        Some(crate::debug::SearchFixture::NoResults) => "우주 정거장".to_string(),
        _ => query.get_untracked(),
    };
    #[cfg(not(debug_assertions))]
    let initial_draft = query.get_untracked();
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
            // The designed classify contract: a category filter alone is an
            // active search, so the results view renders (and pages) even
            // with an empty query — home_sheet's shared category signal
            // reaches this screen without any typing.
            !category.get().is_empty(),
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

    let interest_return_to = RwSignal::new(Screen::Search);
    let home_context = HomeContext {
        screen,
        token,
        selected_article: selected,
        selected_issue,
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

    // Live search: the parent effect in app.rs owns the page-1 request for
    // the committed query. This component owns only the offset load-more:
    // it fetches the next page directly, merges it, and on failure reverts
    // its local pagination snapshot so a retry never skips a page. Debug
    // fixtures bypass the API entirely (README policy).
    #[cfg(debug_assertions)]
    let is_search_fixture = crate::debug::frame_from_query()
        .and_then(crate::debug::DebugFrame::search_fixture)
        .is_some();
    #[cfg(not(debug_assertions))]
    let is_search_fixture = false;
    let page = RwSignal::new(crate::pagination::Pagination::default());
    let loading_more = RwSignal::new(false);
    let load_more_error = RwSignal::new(String::new());
    let save_error = RwSignal::new(String::new());
    // Search results are issue cards, so they share the issue-unit save contract
    // (and the session-scoped saved set) with Home, Saved and Briefing.
    let save_issue = move |issue: crate::types::Issue, save: bool| {
        save_error.set(String::new());
        super::home::spawn_issue_save(
            home_context.state.saved, home_context.token, home_context.screen, issue.id, save,
            Callback::new(move |message| save_error.set(message)),
        );
    };
    // Any new page-1 request (query, filter, sort or error retry) makes the
    // local pagination progress stale, so reset it with the parent request.
    // Ownership of in-flight load-mores is tracked by the parent epoch, not
    // by a local signal, so completions never read disposed state.
    Effect::new(move |_| {
        query.get();
        category.get();
        sort.get();
        refresh.get();
        page.set(crate::pagination::Pagination::default());
        loading_more.set(false);
        load_more_error.set(String::new());
    });
    let load_more = move |_| {
        if loading_more.get_untracked() || is_search_fixture {
            return;
        }
        // Same active-key condition as the parent page-1 request: a
        // committed query OR a category filter alone is paged.
        let raw_query = query.get_untracked();
        let filter_now = category.get_untracked();
        if !super::explore_logic::has_active_search_key(&raw_query, &filter_now) {
            return;
        }
        let snapshot = page.get_untracked();
        if !snapshot.can_load_more() {
            return;
        }
        page.update(|state| {
            state.next_page();
        });
        let offset = page.get_untracked().offset();
        let captured = super::explore_logic::LoadMoreKey {
            term: raw_query,
            filter: filter_now,
            order: sort.get_untracked(),
            refresh: refresh.get_untracked(),
            offset,
        };
        let run_epoch = search_epoch.get_untracked().current();
        loading_more.set(true);
        load_more_error.set(String::new());
        spawn_local(async move {
            let result = api::search_articles(&captured.filter, &captured.term, &captured.order, offset).await;
            // Lifecycle gate, first thing after the await: `screen` is a
            // parent-scoped signal that outlives this component, so a
            // completion resuming after its screen was unmounted returns
            // before any other read — the disposed-signal panic reproduced
            // at this site is structurally unreachable now.
            if screen.get_untracked() != Screen::Search {
                return;
            }
            let context = super::explore_logic::LoadMoreContext {
                term_now: query.get_untracked(),
                filter_now: category.get_untracked(),
                order_now: sort.get_untracked(),
                refresh_now: refresh.get_untracked(),
                list_len: articles.with_untracked(|items| items.len()),
            };
            match super::explore_logic::classify_load_more_completion(
                run_epoch,
                search_epoch.get_untracked().current(),
                &captured,
                &context,
            ) {
                super::explore_logic::LoadMoreOutcome::Discard => {
                    // Ownership or context moved on: the parent request that
                    // bumped the epoch owns loading_more, the page and the
                    // error — this completion writes nothing.
                }
                super::explore_logic::LoadMoreOutcome::Apply => {
                    loading_more.set(false);
                    match result {
                        Ok(data) => {
                            let count = data.items.len();
                            articles.update(|items| crate::pagination::merge_page(items, data.items, offset));
                            page.update(|state| state.accept_page(count));
                        }
                        Err(message) => {
                            page.set(snapshot);
                            load_more_error.set(message);
                        }
                    }
                }
            }
        });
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

            // Figma 15:1522 category-filter row: reuses the shared `category`
            // signal and the Home category-sheet entry point (IA05). The row
            // itself is the FilterTrigger `Type=Primary` contract — label plus a
            // 16px chevron icon at `Prism/Body/15-Medium`.
            <div class="home-filters" role="group" aria-label="검색 분야 필터">
                <button type="button" class="filter-trigger primary"
                    aria-haspopup="dialog"
                    aria-expanded=move || (home_context.state.overlay.get() == HomeOverlay::Category).to_string()
                    on:click=move |_| home_context.state.overlay.set(HomeOverlay::Category)>
                    <span>{move || category_filter_label(&home_context.category.get())}</span>
                    <img src="public/brand/icons/chevron-down.svg" alt=""/>
                </button>
            </div>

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
                        let issue_id = issue.id;
                        let is_saved = home_context.state.saved.with(|state| state.is_saved(issue_id));
                        let pending = Signal::derive(move || home_context.state.saved.with(|state| state.is_pending(issue_id)));
                        let for_save = issue.clone();
                        let for_unsave = issue.clone();
                        view! { <HomeIssueCard context=home_context issue=issue carries_issue_id=false
                            is_saved=is_saved
                            pending=pending
                            on_save=Callback::new(move |()| save_issue(for_save.clone(), true))
                            on_unsave=Callback::new(move |()| save_issue(for_unsave.clone(), false))/> }
                    }).collect_view()}</ul>
                    {(!load_more_error.get().is_empty()).then(|| view! {
                        <p class="home-cursor-warning" role="status">{load_more_error.get()}</p>
                    })}
                    {(!save_error.get().is_empty()).then(|| view! {
                        <p class="home-cursor-warning" role="alert">{save_error.get()}</p>
                    })}
                    {if is_search_fixture {
                        view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
                    } else if loading_more.get() {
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
                        let issue_id = issue.id;
                        let is_saved = home_context.state.saved.with(|state| state.is_saved(issue_id));
                        let pending = Signal::derive(move || home_context.state.saved.with(|state| state.is_pending(issue_id)));
                        let for_save = issue.clone();
                        let for_unsave = issue.clone();
                        view! { <HomeIssueCard context=home_context issue=issue carries_issue_id=false
                            is_saved=is_saved
                            pending=pending
                            on_save=Callback::new(move |()| save_issue(for_save.clone(), true))
                            on_unsave=Callback::new(move |()| save_issue(for_unsave.clone(), false))/> }
                    }).collect_view()}</ul>
                    {(!load_more_error.get().is_empty()).then(|| view! {
                        <p class="home-cursor-warning" role="status">{load_more_error.get()}</p>
                    })}
                    {(!save_error.get().is_empty()).then(|| view! {
                        <p class="home-cursor-warning" role="alert">{save_error.get()}</p>
                    })}
                    {if is_search_fixture {
                        view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
                    } else if loading_more.get() {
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
            <super::home_sheet::HomeSheet context=home_context/>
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
        briefing: None,
    }
}

#[cfg(test)]
mod tests {
    use super::category_filter_label;

    #[test]
    fn the_filter_row_labels_the_active_category_or_all_categories() {
        assert_eq!(category_filter_label(""), "전체 분야");
        assert_eq!(category_filter_label("   "), "전체 분야");
        assert_eq!(category_filter_label("환경"), "환경");
    }
}
