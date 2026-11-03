//! Public issue-feed screen: multi-outlet summary with its source article
//! list. The pool pages by issue (150 per page, API DEC-013), so load-more
//! walks past the live generation into the archive pool.

use {
    super::{
        states::{ErrorState, LoadingState},
        summaries::{ArticleSummary, IssueSummary},
    },
    crate::{
        api,
        core::RequestEpoch,
        pagination,
        types::{Issue, Screen},
    },
    leptos::{prelude::*, task::spawn_local},
};

#[component]
fn IssueBody(
    loading: RwSignal<bool>,
    error: RwSignal<String>,
    items: RwSignal<Vec<Issue>>,
    retry: RwSignal<u32>,
    loading_more: RwSignal<bool>,
    can_load_more: RwSignal<bool>,
    load_more_error: RwSignal<String>,
    on_load_more: Callback<()>,
) -> impl IntoView {
    move || {
        if loading.get() {
            view! { <LoadingState label="이슈를 불러오는 중…"/> }.into_any()
        } else if !error.get().is_empty() {
            view! { <ErrorState title="이슈를 불러오지 못했어요" message=error.get()
                retry_label="다시 시도" on_retry=move |()| retry.update(|n| *n = n.wrapping_add(1))/> }.into_any()
        } else if items.with(Vec::is_empty) {
            view! { <p class="state">"비교할 이슈가 아직 없습니다. 새 이슈가 등록되면 여기에 보여드릴게요."</p> }.into_any()
        } else {
            view! { <IssueCards items=items.get()/>
                {if loading_more.get() {
                    view! { <div class="home-load-more" role="status" aria-live="polite">
                        <img src="public/brand/spinner.png" alt=""/><span>"이슈를 더 불러오고 있어요"</span>
                    </div> }.into_any()
                } else if can_load_more.get() {
                    view! { <button type="button" class="home-load-more-button" on:click=move |_| on_load_more.run(())>
                        "더 불러오기"
                    </button> }.into_any()
                } else {
                    view! { <p class="home-end-of-feed" role="status">"마지막 이슈입니다."</p> }.into_any()
                }}
                {(!load_more_error.get().is_empty()).then(|| view! {
                    <p class="home-cursor-warning" role="status">{load_more_error.get()}</p>
                })}
            }.into_any()
        }
    }
}

#[component]
fn IssueCards(items: Vec<Issue>) -> impl IntoView {
    view! { <ul class="issue-cards" aria-label="다매체 이슈">
        {items.into_iter().map(|issue| view! { <IssueCard issue/> }).collect_view()}
    </ul> }
}

#[component]
fn IssueCard(issue: Issue) -> impl IntoView {
    let source_count = issue.articles.len();
    let articles = issue.articles.clone();
    view! { <li class="issue-card">
        <p class="eyebrow">{issue.category.clone()} " · " {source_count} "개 매체"</p>
        <h2>{issue.title.clone()}</h2>
        <IssueSummary summary=issue.summary.clone() ai_generated=issue.ai_generated articles=articles/>
        <h3>"포함된 기사"</h3>
        <ul class="issue-members" aria-label="이슈 구성 기사">
            {issue.articles.into_iter().map(|article| view! { <li>
                <p class="issue-member-meta">{article.provider.clone()} " · " {article.published_at.clone()}</p>
                <h4>{article.title.clone()}</h4>
                <ArticleSummary article=article/>
            </li> }).collect_view()}
        </ul>
    </li> }
}

#[component]
pub fn Issues(screen: RwSignal<Screen>) -> impl IntoView {
    let items = RwSignal::new(Vec::<Issue>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(String::new());
    let retry = RwSignal::new(0_u32);
    let epoch = RwSignal::new(RequestEpoch::default());
    // Issue-unit paging state: offset counts consumed issues, so a retried
    // page replaces instead of duplicating (merge_page truncates first).
    let offset = RwSignal::new(0_usize);
    let can_load_more = RwSignal::new(false);
    let loading_more = RwSignal::new(false);
    let load_more_error = RwSignal::new(String::new());
    Effect::new(move |_| {
        retry.track();
        epoch.update(|state| {
            state.next();
        });
        let generation = epoch.get_untracked().current();
        loading.set(true);
        error.set(String::new());
        spawn_local(async move {
            let result = api::fetch_issues(None, 0).await;
            if !epoch.get_untracked().accepts(generation) {
                return;
            }
            match result {
                Ok(response) => {
                    let received = response.items.len();
                    items.set(response.items);
                    offset.set(received);
                    can_load_more.set(pagination::issues_can_load_more(0, received));
                },
                Err(message) => error.set(message),
            }
            loading.set(false);
        });
    });
    let load_more = move || {
        let page_offset = offset.get_untracked();
        loading_more.set(true);
        load_more_error.set(String::new());
        epoch.update(|state| {
            state.next();
        });
        let generation = epoch.get_untracked().current();
        spawn_local(async move {
            let result = api::fetch_issues(None, page_offset).await;
            if !epoch.get_untracked().accepts(generation) {
                return;
            }
            match result {
                Ok(response) => {
                    let received = response.items.len();
                    items.update(|existing| pagination::merge_page(existing, response.items, page_offset));
                    match pagination::issues_next_offset(page_offset, received) {
                        Some(next) => {
                            offset.set(next);
                            can_load_more.set(true);
                        },
                        None => can_load_more.set(false),
                    }
                },
                Err(message) => load_more_error.set(message),
            }
            loading_more.set(false);
        });
    };
    view! { <section class="page issue-page" aria-labelledby="issues-title">
        <header class="issue-page-heading">
            <button class="back" on:click=move |_| screen.set(Screen::Home)>"← 홈으로"</button>
            <h1 id="issues-title">"이슈 비교"</h1>
        </header>
        <IssueBody loading=loading error=error items=items retry=retry
            loading_more=loading_more can_load_more=can_load_more
            load_more_error=load_more_error on_load_more=Callback::new(move |()| load_more())/>
    </section> }
}
